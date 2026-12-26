//! Numeric records shared by the Windows core and the optional launcher recorder.
//! No free-form game or user strings cross this boundary.
pub const ENABLE: &str = "LARP_BOREAL_CAPTURE";
pub const FRAME: &str = "@boreal-frame-v1 ";
pub const SYSTEM_V1: &str = "@boreal-system-v1 ";
pub const SYSTEM: &str = "@boreal-system-v2 ";
pub const FRAMES: &str = "elapsed_us,frame_us,world,startup,draws,present_us,gpu_wait_us,pipeline_wait_us,texture_us,textures,limiter_wait_us,prep_us,pre_prep_us,heapfeed_us,thin_wait_us,queued_pipelines,population_pct,hooks,dropped";
pub const SAMPLES: &str = "elapsed_us,cpu_game_pct,cpu_system_pct,cpu_peak_thread_pct,gpu_busy_pct,game_mib,free_ram_mib,commit_free_mib,vram_mib,vram_budget_mib,shared_mib,shared_budget_mib,compiled,loaded,compiling,queued,render_w,render_h,output_w,output_h,vram_target_mib,stream_pressure,paging_stalls";
