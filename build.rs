use winresource::WindowsResource;

fn main() {
	slint_build::compile("ui/main.slint").expect("failed to compile Slint UI");
	#[cfg(windows)]
	{
		WindowsResource::new().set_icon("assets/icon.ico").compile().unwrap();
	}
}
