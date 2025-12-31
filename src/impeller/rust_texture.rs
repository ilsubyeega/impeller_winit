//! Rust-managed Vulkan texture for framebuffer capture and surface composition
//!
//! This module provides an alternative to Impeller's internal texture management
//! by creating Vulkan images directly using ash. This allows:
//! - Full control over texture memory and layout
//! - Direct copying to Wayland swapchain surfaces
//! - Reading back pixels without relying on Impeller internals

use std::ptr;
use std::sync::Arc;

use ash::vk;
use ash::vk::Handle;

use super::context::Context;

/// Error type for Rust-managed texture operations
#[derive(Debug)]
pub enum TextureError {
    NoVulkanInfo,
    ImageCreationFailed,
    MemoryAllocationFailed,
    ImageViewCreationFailed,
    CommandBufferCreationFailed,
    CopyFailed,
    InvalidState,
}

impl std::fmt::Display for TextureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoVulkanInfo => write!(f, "Could not get Vulkan info from context"),
            Self::ImageCreationFailed => write!(f, "Failed to create Vulkan image"),
            Self::MemoryAllocationFailed => write!(f, "Failed to allocate device memory"),
            Self::ImageViewCreationFailed => write!(f, "Failed to create image view"),
            Self::CommandBufferCreationFailed => write!(f, "Failed to create command buffer"),
            Self::CopyFailed => write!(f, "Failed to copy image data"),
            Self::InvalidState => write!(f, "Texture is in an invalid state"),
        }
    }
}

impl std::error::Error for TextureError {}

/// Vulkan device wrapper for texture operations
pub struct VulkanDevice {
    #[allow(dead_code)]
    instance: ash::Instance,
    device: ash::Device,
    #[allow(dead_code)]
    physical_device: vk::PhysicalDevice,
    graphics_queue: vk::Queue,
    #[allow(dead_code)]
    graphics_queue_family: u32,
    command_pool: vk::CommandPool,
    memory_properties: vk::PhysicalDeviceMemoryProperties,
}

impl VulkanDevice {
    /// Create from an Impeller context's Vulkan handles
    pub fn from_impeller_context(context: &Context) -> Result<Self, TextureError> {
        let info = context.get_vulkan_info().ok_or(TextureError::NoVulkanInfo)?;
        
        // Load Vulkan functions using the handles from Impeller
        let entry = ash::Entry::linked();
        
        let instance = unsafe {
            ash::Instance::load(
                entry.static_fn(),
                vk::Instance::from_raw(info.vk_instance as u64),
            )
        };
        
        let device = unsafe {
            ash::Device::load(
                instance.fp_v1_0(),
                vk::Device::from_raw(info.vk_logical_device as u64),
            )
        };
        
        let physical_device = vk::PhysicalDevice::from_raw(info.vk_physical_device as u64);
        
        // Get the graphics queue
        let graphics_queue = unsafe {
            device.get_device_queue(
                info.graphics_queue_family_index,
                info.graphics_queue_index,
            )
        };
        
        // Get memory properties
        let memory_properties = unsafe {
            instance.get_physical_device_memory_properties(physical_device)
        };
        
        // Create command pool for copy operations
        let pool_info = vk::CommandPoolCreateInfo::default()
            .queue_family_index(info.graphics_queue_family_index)
            .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER);
        
        let command_pool = unsafe {
            device.create_command_pool(&pool_info, None)
                .map_err(|_| TextureError::CommandBufferCreationFailed)?
        };
        
        Ok(Self {
            instance,
            device,
            physical_device,
            graphics_queue,
            graphics_queue_family: info.graphics_queue_family_index,
            command_pool,
            memory_properties,
        })
    }
    
    /// Find a suitable memory type index
    fn find_memory_type(&self, type_filter: u32, properties: vk::MemoryPropertyFlags) -> Option<u32> {
        for i in 0..self.memory_properties.memory_type_count {
            let has_type = (type_filter & (1 << i)) != 0;
            let has_props = self.memory_properties.memory_types[i as usize]
                .property_flags
                .contains(properties);
            if has_type && has_props {
                return Some(i);
            }
        }
        None
    }
}

impl Drop for VulkanDevice {
    fn drop(&mut self) {
        unsafe {
            self.device.destroy_command_pool(self.command_pool, None);
            // Note: We don't destroy instance/device as they're owned by Impeller
        }
    }
}

/// A Vulkan texture managed by Rust for framebuffer operations
pub struct RustManagedTexture {
    device: Arc<VulkanDevice>,
    image: vk::Image,
    memory: vk::DeviceMemory,
    image_view: vk::ImageView,
    width: u32,
    height: u32,
    #[allow(dead_code)]
    format: vk::Format,
    current_layout: vk::ImageLayout,
    staging_buffer: Option<StagingBuffer>,
}

struct StagingBuffer {
    buffer: vk::Buffer,
    memory: vk::DeviceMemory,
    size: vk::DeviceSize,
    mapped_ptr: *mut u8,
}

impl RustManagedTexture {
    /// Create a new Rust-managed texture
    pub fn new(device: Arc<VulkanDevice>, width: u32, height: u32) -> Result<Self, TextureError> {
        let format = vk::Format::R8G8B8A8_UNORM;
        
        // Create the image
        let image_info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(format)
            .extent(vk::Extent3D { width, height, depth: 1 })
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(
                vk::ImageUsageFlags::TRANSFER_SRC |
                vk::ImageUsageFlags::TRANSFER_DST |
                vk::ImageUsageFlags::SAMPLED |
                vk::ImageUsageFlags::COLOR_ATTACHMENT
            )
            .sharing_mode(vk::SharingMode::EXCLUSIVE)
            .initial_layout(vk::ImageLayout::UNDEFINED);
        
        let image = unsafe {
            device.device.create_image(&image_info, None)
                .map_err(|_| TextureError::ImageCreationFailed)?
        };
        
        // Allocate memory
        let mem_requirements = unsafe { device.device.get_image_memory_requirements(image) };
        
        let memory_type_index = device
            .find_memory_type(
                mem_requirements.memory_type_bits,
                vk::MemoryPropertyFlags::DEVICE_LOCAL,
            )
            .ok_or(TextureError::MemoryAllocationFailed)?;
        
        let alloc_info = vk::MemoryAllocateInfo::default()
            .allocation_size(mem_requirements.size)
            .memory_type_index(memory_type_index);
        
        let memory = unsafe {
            device.device.allocate_memory(&alloc_info, None)
                .map_err(|_| TextureError::MemoryAllocationFailed)?
        };
        
        unsafe {
            device.device.bind_image_memory(image, memory, 0)
                .map_err(|_| TextureError::MemoryAllocationFailed)?;
        }
        
        // Create image view
        let view_info = vk::ImageViewCreateInfo::default()
            .image(image)
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(format)
            .subresource_range(vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                base_mip_level: 0,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            });
        
        let image_view = unsafe {
            device.device.create_image_view(&view_info, None)
                .map_err(|_| TextureError::ImageViewCreationFailed)?
        };
        
        Ok(Self {
            device,
            image,
            memory,
            image_view,
            width,
            height,
            format,
            current_layout: vk::ImageLayout::UNDEFINED,
            staging_buffer: None,
        })
    }
    
    /// Get texture dimensions
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }
    
    /// Get the Vulkan image handle
    pub fn image(&self) -> vk::Image {
        self.image
    }
    
    /// Get the Vulkan image view handle
    pub fn image_view(&self) -> vk::ImageView {
        self.image_view
    }
    
    /// Transition image layout
    pub fn transition_layout(&mut self, new_layout: vk::ImageLayout) -> Result<(), TextureError> {
        if self.current_layout == new_layout {
            return Ok(());
        }
        
        let cmd_buffer = self.begin_single_time_commands()?;
        
        let (src_access, dst_access, src_stage, dst_stage) = match (self.current_layout, new_layout) {
            (vk::ImageLayout::UNDEFINED, vk::ImageLayout::TRANSFER_DST_OPTIMAL) => (
                vk::AccessFlags::empty(),
                vk::AccessFlags::TRANSFER_WRITE,
                vk::PipelineStageFlags::TOP_OF_PIPE,
                vk::PipelineStageFlags::TRANSFER,
            ),
            (vk::ImageLayout::TRANSFER_DST_OPTIMAL, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL) => (
                vk::AccessFlags::TRANSFER_WRITE,
                vk::AccessFlags::SHADER_READ,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::FRAGMENT_SHADER,
            ),
            (vk::ImageLayout::UNDEFINED, vk::ImageLayout::TRANSFER_SRC_OPTIMAL) => (
                vk::AccessFlags::empty(),
                vk::AccessFlags::TRANSFER_READ,
                vk::PipelineStageFlags::TOP_OF_PIPE,
                vk::PipelineStageFlags::TRANSFER,
            ),
            (vk::ImageLayout::TRANSFER_SRC_OPTIMAL, vk::ImageLayout::TRANSFER_DST_OPTIMAL) => (
                vk::AccessFlags::TRANSFER_READ,
                vk::AccessFlags::TRANSFER_WRITE,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::TRANSFER,
            ),
            (vk::ImageLayout::TRANSFER_DST_OPTIMAL, vk::ImageLayout::TRANSFER_SRC_OPTIMAL) => (
                vk::AccessFlags::TRANSFER_WRITE,
                vk::AccessFlags::TRANSFER_READ,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::TRANSFER,
            ),
            (_, vk::ImageLayout::GENERAL) => (
                vk::AccessFlags::empty(),
                vk::AccessFlags::MEMORY_READ | vk::AccessFlags::MEMORY_WRITE,
                vk::PipelineStageFlags::TOP_OF_PIPE,
                vk::PipelineStageFlags::ALL_COMMANDS,
            ),
            _ => (
                vk::AccessFlags::empty(),
                vk::AccessFlags::empty(),
                vk::PipelineStageFlags::TOP_OF_PIPE,
                vk::PipelineStageFlags::BOTTOM_OF_PIPE,
            ),
        };
        
        let barrier = vk::ImageMemoryBarrier::default()
            .old_layout(self.current_layout)
            .new_layout(new_layout)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(self.image)
            .subresource_range(vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                base_mip_level: 0,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            })
            .src_access_mask(src_access)
            .dst_access_mask(dst_access);
        
        unsafe {
            self.device.device.cmd_pipeline_barrier(
                cmd_buffer,
                src_stage,
                dst_stage,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[barrier],
            );
        }
        
        self.end_single_time_commands(cmd_buffer)?;
        self.current_layout = new_layout;
        
        Ok(())
    }
    
    /// Copy from another Vulkan image (e.g., swapchain image)
    pub fn copy_from_image(
        &mut self,
        src_image: vk::Image,
        src_layout: vk::ImageLayout,
        src_extent: vk::Extent2D,
    ) -> Result<(), TextureError> {
        // Transition our image to transfer destination
        self.transition_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)?;
        
        let cmd_buffer = self.begin_single_time_commands()?;
        
        // Transition source image to transfer source (if needed)
        let src_barrier = vk::ImageMemoryBarrier::default()
            .old_layout(src_layout)
            .new_layout(vk::ImageLayout::TRANSFER_SRC_OPTIMAL)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(src_image)
            .subresource_range(vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                base_mip_level: 0,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            })
            .src_access_mask(vk::AccessFlags::MEMORY_READ)
            .dst_access_mask(vk::AccessFlags::TRANSFER_READ);
        
        unsafe {
            self.device.device.cmd_pipeline_barrier(
                cmd_buffer,
                vk::PipelineStageFlags::ALL_COMMANDS,
                vk::PipelineStageFlags::TRANSFER,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[src_barrier],
            );
        }
        
        // Blit the image (handles format conversion and scaling)
        let src_subresource = vk::ImageSubresourceLayers {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            mip_level: 0,
            base_array_layer: 0,
            layer_count: 1,
        };
        
        let dst_subresource = vk::ImageSubresourceLayers {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            mip_level: 0,
            base_array_layer: 0,
            layer_count: 1,
        };
        
        let blit = vk::ImageBlit {
            src_subresource,
            src_offsets: [
                vk::Offset3D { x: 0, y: 0, z: 0 },
                vk::Offset3D {
                    x: src_extent.width as i32,
                    y: src_extent.height as i32,
                    z: 1,
                },
            ],
            dst_subresource,
            dst_offsets: [
                vk::Offset3D { x: 0, y: 0, z: 0 },
                vk::Offset3D {
                    x: self.width as i32,
                    y: self.height as i32,
                    z: 1,
                },
            ],
        };
        
        unsafe {
            self.device.device.cmd_blit_image(
                cmd_buffer,
                src_image,
                vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                self.image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &[blit],
                vk::Filter::LINEAR,
            );
        }
        
        // Transition source back to original layout
        let src_barrier_back = vk::ImageMemoryBarrier::default()
            .old_layout(vk::ImageLayout::TRANSFER_SRC_OPTIMAL)
            .new_layout(src_layout)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(src_image)
            .subresource_range(vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                base_mip_level: 0,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            })
            .src_access_mask(vk::AccessFlags::TRANSFER_READ)
            .dst_access_mask(vk::AccessFlags::MEMORY_READ);
        
        unsafe {
            self.device.device.cmd_pipeline_barrier(
                cmd_buffer,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::ALL_COMMANDS,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[src_barrier_back],
            );
        }
        
        self.end_single_time_commands(cmd_buffer)?;
        
        Ok(())
    }
    
    /// Copy this texture to another image (e.g., swapchain image for presentation)
    pub fn copy_to_image(
        &mut self,
        dst_image: vk::Image,
        dst_layout: vk::ImageLayout,
        dst_extent: vk::Extent2D,
    ) -> Result<(), TextureError> {
        // Transition our image to transfer source
        self.transition_layout(vk::ImageLayout::TRANSFER_SRC_OPTIMAL)?;
        
        let cmd_buffer = self.begin_single_time_commands()?;
        
        // Transition destination to transfer dst
        let dst_barrier = vk::ImageMemoryBarrier::default()
            .old_layout(dst_layout)
            .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(dst_image)
            .subresource_range(vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                base_mip_level: 0,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            })
            .src_access_mask(vk::AccessFlags::empty())
            .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE);
        
        unsafe {
            self.device.device.cmd_pipeline_barrier(
                cmd_buffer,
                vk::PipelineStageFlags::TOP_OF_PIPE,
                vk::PipelineStageFlags::TRANSFER,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[dst_barrier],
            );
        }
        
        // Blit from our texture to destination
        let src_subresource = vk::ImageSubresourceLayers {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            mip_level: 0,
            base_array_layer: 0,
            layer_count: 1,
        };
        
        let dst_subresource = vk::ImageSubresourceLayers {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            mip_level: 0,
            base_array_layer: 0,
            layer_count: 1,
        };
        
        let blit = vk::ImageBlit {
            src_subresource,
            src_offsets: [
                vk::Offset3D { x: 0, y: 0, z: 0 },
                vk::Offset3D {
                    x: self.width as i32,
                    y: self.height as i32,
                    z: 1,
                },
            ],
            dst_subresource,
            dst_offsets: [
                vk::Offset3D { x: 0, y: 0, z: 0 },
                vk::Offset3D {
                    x: dst_extent.width as i32,
                    y: dst_extent.height as i32,
                    z: 1,
                },
            ],
        };
        
        unsafe {
            self.device.device.cmd_blit_image(
                cmd_buffer,
                self.image,
                vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                dst_image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &[blit],
                vk::Filter::LINEAR,
            );
        }
        
        // Transition destination back to original layout (usually PRESENT_SRC)
        let dst_barrier_back = vk::ImageMemoryBarrier::default()
            .old_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
            .new_layout(dst_layout)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(dst_image)
            .subresource_range(vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                base_mip_level: 0,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            })
            .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
            .dst_access_mask(vk::AccessFlags::MEMORY_READ);
        
        unsafe {
            self.device.device.cmd_pipeline_barrier(
                cmd_buffer,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::BOTTOM_OF_PIPE,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[dst_barrier_back],
            );
        }
        
        self.end_single_time_commands(cmd_buffer)?;
        
        Ok(())
    }
    
    /// Download texture contents to CPU memory as RGBA
    pub fn download_rgba(&mut self) -> Result<Vec<u8>, TextureError> {
        let buffer_size = (self.width * self.height * 4) as vk::DeviceSize;
        
        // Create or reuse staging buffer
        self.ensure_staging_buffer(buffer_size)?;
        
        // Transition to transfer source
        self.transition_layout(vk::ImageLayout::TRANSFER_SRC_OPTIMAL)?;
        
        let cmd_buffer = self.begin_single_time_commands()?;
        
        let staging = self.staging_buffer.as_ref().unwrap();
        
        // Copy image to buffer
        let region = vk::BufferImageCopy {
            buffer_offset: 0,
            buffer_row_length: 0,
            buffer_image_height: 0,
            image_subresource: vk::ImageSubresourceLayers {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                mip_level: 0,
                base_array_layer: 0,
                layer_count: 1,
            },
            image_offset: vk::Offset3D { x: 0, y: 0, z: 0 },
            image_extent: vk::Extent3D {
                width: self.width,
                height: self.height,
                depth: 1,
            },
        };
        
        unsafe {
            self.device.device.cmd_copy_image_to_buffer(
                cmd_buffer,
                self.image,
                vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                staging.buffer,
                &[region],
            );
        }
        
        self.end_single_time_commands(cmd_buffer)?;
        
        // Read from staging buffer
        let staging = self.staging_buffer.as_ref().unwrap();
        let mut data = vec![0u8; buffer_size as usize];
        unsafe {
            ptr::copy_nonoverlapping(staging.mapped_ptr, data.as_mut_ptr(), buffer_size as usize);
        }
        
        Ok(data)
    }
    
    /// Clear the texture to a solid color
    pub fn clear(&mut self, r: f32, g: f32, b: f32, a: f32) -> Result<(), TextureError> {
        self.transition_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)?;
        
        let cmd_buffer = self.begin_single_time_commands()?;
        
        let clear_value = vk::ClearColorValue {
            float32: [r, g, b, a],
        };
        
        let range = vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        };
        
        unsafe {
            self.device.device.cmd_clear_color_image(
                cmd_buffer,
                self.image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &clear_value,
                &[range],
            );
        }
        
        self.end_single_time_commands(cmd_buffer)?;
        
        Ok(())
    }
    
    /// Upload RGBA pixel data to the texture from CPU memory
    pub fn upload_rgba(&mut self, data: &[u8]) -> Result<(), TextureError> {
        let expected_size = (self.width * self.height * 4) as usize;
        if data.len() != expected_size {
            return Err(TextureError::InvalidState);
        }
        
        let buffer_size = expected_size as vk::DeviceSize;
        
        // Create or reuse staging buffer
        self.ensure_upload_staging_buffer(buffer_size)?;
        
        // Copy data to staging buffer
        let staging = self.staging_buffer.as_ref().unwrap();
        unsafe {
            ptr::copy_nonoverlapping(data.as_ptr(), staging.mapped_ptr, expected_size);
        }
        
        // Transition to transfer destination
        self.transition_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)?;
        
        let cmd_buffer = self.begin_single_time_commands()?;
        
        let staging = self.staging_buffer.as_ref().unwrap();
        
        // Copy buffer to image
        let region = vk::BufferImageCopy {
            buffer_offset: 0,
            buffer_row_length: 0,
            buffer_image_height: 0,
            image_subresource: vk::ImageSubresourceLayers {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                mip_level: 0,
                base_array_layer: 0,
                layer_count: 1,
            },
            image_offset: vk::Offset3D { x: 0, y: 0, z: 0 },
            image_extent: vk::Extent3D {
                width: self.width,
                height: self.height,
                depth: 1,
            },
        };
        
        unsafe {
            self.device.device.cmd_copy_buffer_to_image(
                cmd_buffer,
                staging.buffer,
                self.image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &[region],
            );
        }
        
        self.end_single_time_commands(cmd_buffer)?;
        
        Ok(())
    }
    
    // Helper: Create staging buffer for upload (needs TRANSFER_SRC)
    fn ensure_upload_staging_buffer(&mut self, size: vk::DeviceSize) -> Result<(), TextureError> {
        if let Some(ref staging) = self.staging_buffer {
            if staging.size >= size {
                return Ok(());
            }
            // Need larger buffer, destroy old one
            unsafe {
                self.device.device.unmap_memory(staging.memory);
                self.device.device.destroy_buffer(staging.buffer, None);
                self.device.device.free_memory(staging.memory, None);
            }
        }
        
        let buffer_info = vk::BufferCreateInfo::default()
            .size(size)
            .usage(vk::BufferUsageFlags::TRANSFER_SRC | vk::BufferUsageFlags::TRANSFER_DST)
            .sharing_mode(vk::SharingMode::EXCLUSIVE);
        
        let buffer = unsafe {
            self.device.device.create_buffer(&buffer_info, None)
                .map_err(|_| TextureError::MemoryAllocationFailed)?
        };
        
        let mem_requirements = unsafe { self.device.device.get_buffer_memory_requirements(buffer) };
        
        let memory_type_index = self.device
            .find_memory_type(
                mem_requirements.memory_type_bits,
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
            )
            .ok_or(TextureError::MemoryAllocationFailed)?;
        
        let alloc_info = vk::MemoryAllocateInfo::default()
            .allocation_size(mem_requirements.size)
            .memory_type_index(memory_type_index);
        
        let memory = unsafe {
            self.device.device.allocate_memory(&alloc_info, None)
                .map_err(|_| TextureError::MemoryAllocationFailed)?
        };
        
        unsafe {
            self.device.device.bind_buffer_memory(buffer, memory, 0)
                .map_err(|_| TextureError::MemoryAllocationFailed)?;
        }
        
        let mapped_ptr = unsafe {
            self.device.device.map_memory(memory, 0, size, vk::MemoryMapFlags::empty())
                .map_err(|_| TextureError::MemoryAllocationFailed)? as *mut u8
        };
        
        self.staging_buffer = Some(StagingBuffer {
            buffer,
            memory,
            size,
            mapped_ptr,
        });
        
        Ok(())
    }
    
    // Helper: Create staging buffer for readback
    fn ensure_staging_buffer(&mut self, size: vk::DeviceSize) -> Result<(), TextureError> {
        if let Some(ref staging) = self.staging_buffer {
            if staging.size >= size {
                return Ok(());
            }
            // Need larger buffer, destroy old one
            unsafe {
                self.device.device.unmap_memory(staging.memory);
                self.device.device.destroy_buffer(staging.buffer, None);
                self.device.device.free_memory(staging.memory, None);
            }
        }
        
        let buffer_info = vk::BufferCreateInfo::default()
            .size(size)
            .usage(vk::BufferUsageFlags::TRANSFER_DST)
            .sharing_mode(vk::SharingMode::EXCLUSIVE);
        
        let buffer = unsafe {
            self.device.device.create_buffer(&buffer_info, None)
                .map_err(|_| TextureError::MemoryAllocationFailed)?
        };
        
        let mem_requirements = unsafe { self.device.device.get_buffer_memory_requirements(buffer) };
        
        let memory_type_index = self.device
            .find_memory_type(
                mem_requirements.memory_type_bits,
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
            )
            .ok_or(TextureError::MemoryAllocationFailed)?;
        
        let alloc_info = vk::MemoryAllocateInfo::default()
            .allocation_size(mem_requirements.size)
            .memory_type_index(memory_type_index);
        
        let memory = unsafe {
            self.device.device.allocate_memory(&alloc_info, None)
                .map_err(|_| TextureError::MemoryAllocationFailed)?
        };
        
        unsafe {
            self.device.device.bind_buffer_memory(buffer, memory, 0)
                .map_err(|_| TextureError::MemoryAllocationFailed)?;
        }
        
        let mapped_ptr = unsafe {
            self.device.device.map_memory(memory, 0, size, vk::MemoryMapFlags::empty())
                .map_err(|_| TextureError::MemoryAllocationFailed)? as *mut u8
        };
        
        self.staging_buffer = Some(StagingBuffer {
            buffer,
            memory,
            size,
            mapped_ptr,
        });
        
        Ok(())
    }
    
    // Helper: Begin single-time command buffer
    fn begin_single_time_commands(&self) -> Result<vk::CommandBuffer, TextureError> {
        let alloc_info = vk::CommandBufferAllocateInfo::default()
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_pool(self.device.command_pool)
            .command_buffer_count(1);
        
        let cmd_buffer = unsafe {
            self.device.device.allocate_command_buffers(&alloc_info)
                .map_err(|_| TextureError::CommandBufferCreationFailed)?[0]
        };
        
        let begin_info = vk::CommandBufferBeginInfo::default()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        
        unsafe {
            self.device.device.begin_command_buffer(cmd_buffer, &begin_info)
                .map_err(|_| TextureError::CommandBufferCreationFailed)?;
        }
        
        Ok(cmd_buffer)
    }
    
    // Helper: End and submit single-time command buffer
    fn end_single_time_commands(&self, cmd_buffer: vk::CommandBuffer) -> Result<(), TextureError> {
        unsafe {
            self.device.device.end_command_buffer(cmd_buffer)
                .map_err(|_| TextureError::CopyFailed)?;
        }
        
        let cmd_buffers = [cmd_buffer];
        let submit_info = vk::SubmitInfo::default()
            .command_buffers(&cmd_buffers);
        
        unsafe {
            self.device.device.queue_submit(
                self.device.graphics_queue,
                &[submit_info],
                vk::Fence::null(),
            ).map_err(|_| TextureError::CopyFailed)?;
            
            self.device.device.queue_wait_idle(self.device.graphics_queue)
                .map_err(|_| TextureError::CopyFailed)?;
            
            self.device.device.free_command_buffers(self.device.command_pool, &cmd_buffers);
        }
        
        Ok(())
    }
}

impl Drop for RustManagedTexture {
    fn drop(&mut self) {
        unsafe {
            if let Some(staging) = self.staging_buffer.take() {
                self.device.device.unmap_memory(staging.memory);
                self.device.device.destroy_buffer(staging.buffer, None);
                self.device.device.free_memory(staging.memory, None);
            }
            self.device.device.destroy_image_view(self.image_view, None);
            self.device.device.destroy_image(self.image, None);
            self.device.device.free_memory(self.memory, None);
        }
    }
}

/// Compositor for combining Impeller rendering with Rust-managed textures
pub struct TextureCompositor {
    device: Arc<VulkanDevice>,
    capture_texture: Option<RustManagedTexture>,
}

impl TextureCompositor {
    /// Create a new compositor from an Impeller context
    pub fn new(context: &Context) -> Result<Self, TextureError> {
        let device = Arc::new(VulkanDevice::from_impeller_context(context)?);
        Ok(Self {
            device,
            capture_texture: None,
        })
    }
    
    /// Ensure capture texture exists with the given size
    pub fn ensure_capture_texture(&mut self, width: u32, height: u32) -> Result<&mut RustManagedTexture, TextureError> {
        let needs_new = match &self.capture_texture {
            Some(tex) => tex.width != width || tex.height != height,
            None => true,
        };
        
        if needs_new {
            self.capture_texture = Some(RustManagedTexture::new(Arc::clone(&self.device), width, height)?);
        }
        
        self.capture_texture.as_mut().ok_or(TextureError::InvalidState)
    }
    
    /// Get the capture texture
    pub fn capture_texture(&self) -> Option<&RustManagedTexture> {
        self.capture_texture.as_ref()
    }
    
    /// Get mutable capture texture
    pub fn capture_texture_mut(&mut self) -> Option<&mut RustManagedTexture> {
        self.capture_texture.as_mut()
    }
    
    /// Get the underlying Vulkan device
    pub fn device(&self) -> &Arc<VulkanDevice> {
        &self.device
    }
}
