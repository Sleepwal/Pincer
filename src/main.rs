mod capture;
mod preview;
mod selection;

use iced::widget::{button, column, text, image as widget_image};
use iced::{
    mouse::{self},
    Theme, Element, Task, Point, Size
};

use capture::ScreenCapture;
use selection::SelectionState;
use preview::PreviewWindow;

#[derive(Debug, Clone)]
enum Message {
    StartCapture,
    MousePressed(Point),
    MouseMoved(Point),
    MouseReleased,
    KeyPressed(String),
    SelectionConfirmed,
    SelectionCancelled,
    SaveImage,
    CopyToClipboard,
}

struct PincerApp {
    state: AppState,
}

enum AppState {
    Idle,
    Selecting(SelectingState),
    Previewing(PreviewWindow),
}

struct SelectingState {
    selection: SelectionState,
    is_dragging: bool,
}

fn main() -> iced::Result {
    iced::application(PincerApp::new, PincerApp::update, PincerApp::view)
        .title(title_fn)
        .window(iced::window::Settings {
            size: Size::new(800.0, 600.0),
            ..Default::default()
        })
        .theme(theme_fn)
        .run()
}

fn title_fn(app: &PincerApp) -> String {
    match &app.state {
        AppState::Idle => String::from("Pincer - 截图工具"),
        AppState::Selecting(_) => String::from("Pincer - 选择区域"),
        AppState::Previewing(_) => String::from("Pincer - 预览"),
    }
}

fn theme_fn(_: &PincerApp) -> Theme {
    Theme::Dark
}

impl PincerApp {
    fn new() -> (Self, Task<Message>) {
        (
            PincerApp {
                state: AppState::Idle,
            },
            Task::none(),
        )
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::StartCapture => {
                let screen_capture = ScreenCapture::new();
                
                match screen_capture.capture_screen() {
                    Ok(image_handle) => {
                        let selection = SelectionState::new(image_handle);
                        self.state = AppState::Selecting(SelectingState {
                            selection,
                            is_dragging: false,
                        });
                    }
                    Err(e) => {
                        eprintln!("截图失败: {}", e);
                    }
                }
            }
            
            Message::MousePressed(position) => {
                if let AppState::Selecting(state) = &mut self.state {
                    state.is_dragging = true;
                    state.selection.update(selection::SelectionMessage::StartSelection(position));
                }
            }
            
            Message::MouseMoved(position) => {
                if let AppState::Selecting(state) = &mut self.state {
                    if state.is_dragging {
                        state.selection.update(selection::SelectionMessage::UpdateSelection(position));
                    }
                }
            }
            
            Message::MouseReleased => {
                if let AppState::Selecting(state) = &mut self.state {
                    if state.is_dragging {
                        state.selection.update(selection::SelectionMessage::EndSelection(Point::ORIGIN));
                        state.is_dragging = false;
                    }
                }
            }
            
            Message::KeyPressed(key) => {
                if let AppState::Selecting(state) = &mut self.state {
                    match key.as_str() {
                        "enter" | "return" => {
                            if state.selection.is_valid_selection() {
                                if let Some(cropped) = state.selection.get_cropped_image() {
                                    self.state = AppState::Previewing(PreviewWindow::new(cropped));
                                }
                            }
                        }
                        "escape" => {
                            self.state = AppState::Idle;
                        }
                        _ => {}
                    }
                }
            }
            
            _ => {}
        }
        
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        match &self.state {
            AppState::Idle => {
                column![
                    text("Pincer 截图工具").size(40),
                    text("点击下方按钮开始截图").size(20),
                    button(text("开始截图").size(24))
                        .on_press(Message::StartCapture)
                        .padding(20)
                        .style(button::primary),
                ]
                .align_x(iced::Alignment::Center)
                .spacing(20)
                .padding(50)
                .into()
            }
            
            AppState::Selecting(state) => {
                let image_handle = state.selection.get_full_image_handle();
                
                column![
                    widget_image(image_handle).width(iced::Length::Fill).height(iced::Length::Fill),
                    text(format!(
                        "{} | 拖动选择区域 | Enter确认 Esc取消",
                        state.selection.get_size_info().unwrap_or_default()
                    )).size(16).style(text::primary),
                ]
                .into()
            }
            
            AppState::Previewing(preview) => {
                column![
                    text("截图预览").size(28),
                    widget_image(preview.get_image_handle().clone()),
                    column!(
                        button(text("保存").size(16))
                            .on_press(Message::SaveImage)
                            .padding([5, 15]),
                        button(text("复制到剪贴板").size(16))
                            .on_press(Message::CopyToClipboard)
                            .padding([5, 15]),
                        button(text("返回").size(16))
                            .on_press(Message::SelectionCancelled)
                            .padding([5, 15]),
                    ).spacing(10).align_x(iced::Alignment::Center),
                ]
                .align_x(iced::Alignment::Center)
                .spacing(15)
                .padding(30)
                .into()
            }
        }
    }
}
