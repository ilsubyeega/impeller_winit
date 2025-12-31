[Impeller] libImpeller: Allow explicit resizing of Vulkan swapchains. #163070

When the swapchain says its out-of-date, we attempt to read the underlying surface size and re-create the swapchain at that size automatically (subject to a specific number of retries). However, on some platforms, the surface size reported by the Vulkan API may be stale for several frames. Those platforms must explicitly set the swapchain size using out-of-band (to Vulkan) APIs.

The API to explicitly set the swapchain size on such platforms must be exposed.