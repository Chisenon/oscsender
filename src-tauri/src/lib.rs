use std::sync::Mutex;
use tauri::State;
use std::net::{UdpSocket, SocketAddr};
use rosc::{OscPacket, OscMessage, OscType};

struct AppState {
    counter: Mutex<i32>,
}

// OSCの送信関数
fn send_osc_message(value: i32) -> Result<(), Box<dyn std::error::Error>> {
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    // コレは送信先
    let vrchat_addr: SocketAddr = "127.0.0.1:9000".parse()?;
    
    // OSCメッセージを作成
    let osc_message = OscMessage {
        addr: "/avatar/parameters/VRCOSC/Heartrate/Value".to_string(),
        args: vec![OscType::Int(value)],
    };
    
    let packet = OscPacket::Message(osc_message);
    let encoded = rosc::encoder::encode(&packet)?;
    
    // VRChatに送信
    socket.send_to(&encoded, vrchat_addr)?;
    
    println!("OSC送信: /avatar/parameters/VRCOSC/Heartrate/Value = {} -> {}へ送信しました", value, vrchat_addr);
    
    Ok(())
}

#[tauri::command]
fn increment(state: State<AppState>) -> i32 {
    let mut counter = state.counter.lock().unwrap();
    *counter += 1;
    let value = *counter;
    
    // OSCメッセージを送信
    if let Err(e) = send_osc_message(value) {
        eprintln!("OSC送信エラー: {}", e);
    }
    
    value
}

// 数値を1減らすコマンド
#[tauri::command]
fn decrement(state: State<AppState>) -> i32 {
    let mut counter = state.counter.lock().unwrap();
    *counter -= 1;
    let value = *counter;
    
    if let Err(e) = send_osc_message(value) {
        eprintln!("OSC送信エラー: {}", e);
    }
    
    value
}

// 現在の数値を取得するコマンド
#[tauri::command]
fn get_value(state: State<AppState>) -> i32 {
    let counter = state.counter.lock().unwrap();
    *counter
}

// 数値を指定した値に設定するコマンド
#[tauri::command]
fn set_value(state: State<AppState>, value: i32) -> i32 {
    let mut counter = state.counter.lock().unwrap();
    *counter = value;
    
    // OSCメッセージを送信
    if let Err(e) = send_osc_message(value) {
        eprintln!("OSC送信エラー: {}", e);
    }
    
    value
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            counter: Mutex::new(0),
        })
        .invoke_handler(tauri::generate_handler![increment, decrement, get_value, set_value])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
