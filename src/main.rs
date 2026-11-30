mod renderer;
mod game;

use game::Game;

use glutin::{Api, ContextBuilder, GlRequest};
use glutin::event::{Event, WindowEvent};
use glutin::event_loop::{EventLoop, ControlFlow};
use glutin::window::{WindowBuilder};

fn main() {
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new().with_title("Shooter");

    let gl_context = ContextBuilder::new()
        .with_gl(GlRequest::Specific(Api::OpenGl, (3, 3)))
        .build_windowed(window, &event_loop)
        .expect("Cannot create windowed context");

    let gl_context = unsafe {
        gl_context.make_current().expect("Failed to make context current")
    };

    gl::load_with(|ptr| gl_context.get_proc_address(ptr) as *const _);

    let mut game = Game::new().expect("Game init error");

    unsafe {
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

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Poll;

        match event {
            Event::LoopDestroyed => (),
            Event::WindowEvent { event, .. } => 
                match event {
                    WindowEvent::Resized(new_window_size) => {
                        unsafe {
                            gl_context.resize(new_window_size);
                            gl::Viewport(
                                0,
                                0,
                                new_window_size.width as i32,
                                new_window_size.height as i32
                            );
                        }
                    },
                    WindowEvent::CloseRequested => *control_flow = ControlFlow::Exit,
                    _ => (),
                },
            Event::RedrawRequested(_) => {
                game.tick();
                game.draw().expect("Game draw error");
                gl_context.swap_buffers().unwrap();
            },
            Event::MainEventsCleared => gl_context.window().request_redraw(),
            _ => (),
        }
    });
}
