use macroquad::prelude::*;

struct DraggableRect {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    color: Color,
    is_dragging: bool,
    // Almacena la distancia entre el puntero del mouse y la esquina 
    // superior izquierda del rectángulo al momento de hacer clic.
    offset_x: f32,
    offset_y: f32,
}

impl DraggableRect {
    fn new(x: f32, y: f32, width: f32, height: f32, color: Color) -> Self {
        Self {
            x,
            y,
            width,
            height,
            color,
            is_dragging: false,
            offset_x: 0.0,
            offset_y: 0.0,
        }
    }

    fn update(&mut self) {
        let (mouse_x, mouse_y) = mouse_position();

        // 1. Detectar el inicio del arrastre (Click Izquierdo)
        if is_mouse_button_pressed(MouseButton::Left) {
            // Verificar si el mouse está dentro de los límites del rectángulo
            if mouse_x >= self.x
                && mouse_x <= self.x + self.width
                && mouse_y >= self.y
                && mouse_y <= self.y + self.height
            {
                self.is_dragging = true;
                // Calculamos el offset para que el rectángulo no "salte" al centro del mouse
                self.offset_x = mouse_x - self.x;
                self.offset_y = mouse_y - self.y;
            }
        }

        // 2. Mientras se mantiene presionado, se actualiza la posición
        if self.is_dragging {
            if is_mouse_button_down(MouseButton::Left) {
                self.x = mouse_x - self.offset_x;
                self.y = mouse_y - self.offset_y;
            } else {
                // Si sueltan el botón, se termina el arrastre
                self.is_dragging = false;
            }
        }
    }

    fn draw(&self) {
        // Cambiamos sutilmente el color si se está arrastrando (opcional)
        let render_color = if self.is_dragging {
            Color::new(self.color.r * 1.2, self.color.g * 1.2, self.color.b * 1.2, 1.0)
        } else {
            self.color
        };

        draw_rectangle(self.x, self.y, self.width, self.height, render_color);
        
        // Dibujar un borde para que se vea más definido
        draw_rectangle_lines(self.x, self.y, self.width, self.height, 2.0, BLACK);
    }
}

#[macroquad::main("Drag and Drop con Macroquad")]
async fn main() {
    // Inicializamos nuestro objeto arrastrable en el centro de la pantalla
    let mut box_target = DraggableRect::new(150.0, 150.0, 120.0, 120.0, MAROON);

    loop {
        clear_background(LIGHTGRAY);

        // Actualizar lógica de estados
        box_target.update();

        // Dibujar en pantalla
        box_target.draw();

        // Texto informativo
        draw_text("Haz clic y arrastra el cuadrado", 20.0, 30.0, 24.0, DARKGRAY);

        next_frame().await
    }
}