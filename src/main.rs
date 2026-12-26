mod renderer;
mod game;
mod object_manager;

use game::Game;

use glutin::dpi::PhysicalPosition;
use glutin::{Api, ContextBuilder, ContextWrapper, GlRequest, PossiblyCurrent};
use glutin::event::{Event, WindowEvent, VirtualKeyCode, DeviceEvent, ElementState};
use glutin::event_loop::{EventLoop, ControlFlow};
use glutin::window::{Window, WindowBuilder, Fullscreen};
use std::time::{Duration, Instant};

fn reset_cursor_position(gl_context: &ContextWrapper<PossiblyCurrent, Window>) {
    let window_size = gl_context.window().inner_size();

    gl_context.window().set_cursor_position(
        PhysicalPosition::new(
            window_size.width / 2,
            window_size.height / 2
        )
    ).expect("Cannot move cursor");
}

fn main() {
    const TARGET_FPS: f32 = 60.0;

    let frame_duration = Duration::from_secs_f32(1.0 / TARGET_FPS);
    let mut next_frame = Instant::now();
    
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new().with_title("Shooter");

    let gl_context = ContextBuilder::new()
        .with_gl(GlRequest::Specific(Api::OpenGl, (3, 3)))
        .with_vsync(false)
        .with_depth_buffer(24)
        .build_windowed(window, &event_loop)
        .expect("Cannot create windowed context");

    let gl_context = unsafe {
        gl_context.make_current().expect("Failed to make context current")
    };

    gl::load_with(|ptr| gl_context.get_proc_address(ptr) as *const _);

    let size = gl_context.window().inner_size();
    let mut game = Game::new(size.width as f64, size.height as f64).expect("Game init error");

    unsafe {
        gl::Enable(gl::DEPTH_TEST);
        gl::DepthFunc(gl::LESS);
        gl::DepthMask(gl::TRUE);
        gl::DepthRange(0.0, 1.0);
        gl::ClearDepth(1.0);
        
        for (name, param) in [
            ("Vendor", gl::VENDOR),
            ("Renderer", gl::RENDERER),
            ("OpenGL", gl::VERSION),
            ("GLSL", gl::SHADING_LANGUAGE_VERSION),
        ] {
            let ptr = gl::GetString(param);
            if !ptr.is_null() {
                let value = std::ffi::CStr::from_ptr(ptr.cast());
                println!("{}: {}", name, value.to_string_lossy());
            }
        }
    }

    gl_context.window().set_cursor_visible(false);
    reset_cursor_position(&gl_context);

    event_loop.run(move |event, _, control_flow| {
        match event {
            Event::LoopDestroyed => (),
            Event::WindowEvent { event, .. } => 
                match event {
                    WindowEvent::Resized(new_window_size) => {
                        gl_context.resize(new_window_size);
                        game.window_resize(new_window_size.width as f64, new_window_size.height as f64);
                        unsafe {
                            gl::Viewport(
                                0,
                                0,
                                new_window_size.width as i32,
                                new_window_size.height as i32
                            );
                        }
                    },
                    WindowEvent::CloseRequested => *control_flow = ControlFlow::Exit,
                    WindowEvent::KeyboardInput { input, .. } => {
                        match input.virtual_keycode {
                            Some(key) => match key {
                                VirtualKeyCode::Escape => control_flow.set_exit(),
                                VirtualKeyCode::F11 => if input.state == ElementState::Pressed {
                                    gl_context.window().set_fullscreen(
                                        match gl_context.window().fullscreen() {
                                            Some(_) => None,
                                            None => Some(Fullscreen::Borderless(None))
                                        }
                                    )
                                },
                                _ => game.handle_key_event(key, input.state)
                            },
                            None => ()
                        }
                    },
                    WindowEvent::MouseInput { state, button, .. }
                        => game.handle_mouse_input(button, state),
                    _ => (),
                },
                Event::DeviceEvent {
                    event: DeviceEvent::MouseMotion { delta },
                    .. 
                } => {
                    game.handle_mouse_move(delta);
                    reset_cursor_position(&gl_context);
                },
            Event::RedrawRequested(_) => {
                game.tick();
                game.draw().expect("Game draw error");
                gl_context.swap_buffers().unwrap();
            },
            Event::MainEventsCleared => {
                let now = Instant::now();

                if now >= next_frame {
                    next_frame = now + frame_duration;
                    gl_context.window().request_redraw();
                }

                *control_flow = ControlFlow::WaitUntil(next_frame);
            },
            _ => (),
        }
    });
}
