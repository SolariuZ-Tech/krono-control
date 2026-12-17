# Krono Control — Guía de usuario

[Volver al README](../../README.es.md) · [English](../en/USER_GUIDE.md) · [Català](../ca/GUIA_USUARI.md)

## 1. ¿Para qué sirve Krono Control?

Krono Control es una aplicación de escritorio para estudiantes. Reúne el control de faltas, el horario diario y semanal, las tareas y los exámenes, y las notas tipo post-it. Funciona sin conexión y guarda la información en tu propio ordenador.

![Ventana principal de Krono Control](../assets/screenshots/es/overview.png)

## 2. Primer inicio y configuración

1. Abre Krono Control. La configuración inicial incluye tres asignaturas de ejemplo; sustitúyelas por las tuyas.
2. Entra en **Ajustes**.
3. Selecciona el idioma de la interfaz: español, inglés o catalán.
4. Elige cómo quieres llamar a las asignaturas (por ejemplo, Módulos, Asignaturas o Cursos).
5. Si quieres, introduce el centro, curso/grupo y nombre.
6. Configura las semanas del curso, el límite de faltas en porcentaje y la duración de cada clase.
7. Añade tus asignaturas: código, nombre, clases por semana, horas totales opcionales y color.
8. Crea el horario de lunes a viernes añadiendo franjas horarias y asignando una asignatura a cada una.

![Configuración inicial](../assets/screenshots/es/settings.png)

Si dejas vacías las horas totales de una asignatura (Auto), la aplicación las calcula mediante clases por semana × semanas del curso × duración de clase. El número de clases semanales se actualiza según el horario que crees.

## 3. Faltas

La sección Faltas muestra las horas faltadas, el porcentaje consumido, una barra de progreso y el margen restante para cada asignatura. Una fila GLOBAL muestra el total conjunto.

![Resumen de faltas](../assets/screenshots/es/attendance.png)

Los colores indican cuánto margen has consumido:
- Verde/azul: menos de la mitad del margen.
- Amarillo/naranja: la mitad o más.
- Rojo: 95 % o más, o quedan menos de 0,9 puntos porcentuales para alcanzar el límite.

Utiliza los filtros para ver todas las faltas, solo las injustificadas o solo las justificadas.

Para añadir una falta:
1. Selecciona la asignatura.
2. Elige la fecha.
3. Introduce la cantidad en clases u horas.
4. Marca **Justif.** si corresponde.
5. Añade una nota opcional y pulsa **Añadir**.

Debajo del formulario, el **calendario de faltas** muestra los meses con faltas, agrupados por año. Pasa el ratón por un día marcado para ver el resumen, o haz clic para editar o borrar. Azul es justificada, verde es injustificada y un día partido tiene ambas. También puedes filtrarlo por asignatura.

## 4. Horario

### Hoy

La vista Hoy muestra las clases del día y su estado: cuándo empiezan, si están en curso y cuándo han terminado.

![Horario de hoy](../assets/screenshots/es/timetable-today.png)

Junto a cada clase:
- **Falta** registra una falta injustificada de esa clase.
- **Justif.** registra una falta justificada.
- Si ya hay una falta registrada, aparece su etiqueta y un control para eliminarla y deshacer el registro.

Las tareas y los exámenes que vencen hoy aparecen debajo de la asignatura como etiquetas. Púlsalas para abrir la tarea correspondiente.

### Semana

La vista Semana muestra el horario de lunes a viernes, las fechas, resalta el día actual y muestra las tareas asociadas a cada día.

![Horario semanal](../assets/screenshots/es/timetable-week.png)

## 5. Tareas y exámenes

Escribe un título, selecciona una asignatura, elige el tipo (Tarea o Examen), vincula una nota si quieres, indica la fecha y hora límite y pulsa **Añadir**.

![Tareas y exámenes](../assets/screenshots/es/tasks.png)

- Pulsa el círculo para marcar un elemento como completado. Los elementos completados pasan al final y aparecen atenuados.
- La etiqueta de estado indica el tiempo restante: verde (más de 24 horas), naranja (menos de 24 horas) y rojo (vencida).
- Pulsa **+ Nota** para crear una nota vinculada o la etiqueta de nota para abrir una que ya exista.

## 6. Notas

Filtra las notas por asignatura o selecciona **General** y pulsa **Nueva nota**. Puedes elegir un color, fijar una nota arriba y vincularla a una tarea.

![Notas](../assets/screenshots/es/notes.png)

Pulsa una nota para abrirla en una vista ampliada. Las notas largas se recortan en la tarjeta, pero se muestran completas en la vista ampliada.

### Formato del texto

| Escribe | Resultado |
|---|---|
| `**texto**` | Negrita |
| `*texto*` | Cursiva |
| `***texto***` | Negrita y cursiva |
| `__texto__` | Subrayado |
| `==texto==` | Resaltado |
| `- elemento` | Lista con viñetas |
| `1. elemento` | Lista numerada |
| Tab o dos espacios al inicio | Sangría (hasta 6 niveles) |
| `https://...` | Enlace pulsable |

## 7. Ajustes y plantillas de horario

Ajustes contiene la configuración inicial y otras opciones.

![Ajustes](../assets/screenshots/es/settings.png)

- **Exportar plantilla:** guarda un archivo `.json` con los ajustes, las asignaturas y el horario. No incluye faltas, tareas ni notas. Sirve para compartir un horario.
- **Importar plantilla:** carga un archivo `.json` y **reemplaza los datos actuales incluidos en la plantilla**. Haz una copia de seguridad antes.
- **Vaciar horario:** deja vacías las franjas horarias, pero conserva las asignaturas y las faltas.

![Importación y exportación de plantillas](../assets/screenshots/es/templates.png)

## 8. Segundo plano y notificaciones (Windows)

En Windows, cerrar la ventana principal oculta la aplicación en la bandeja del sistema; no necesariamente cierra el programa. Selecciona el icono de la bandeja para volver a abrirla. Para salir completamente, haz clic derecho en el icono y selecciona **Salir**.

Solo se permite una instancia. Si vuelves a abrir la aplicación mientras ya está ejecutándose, se mostrará la ventana existente.

La aplicación puede iniciarse con Windows en segundo plano. Las notificaciones de tareas se envían cuando falta menos de un día, menos de una hora y cuando el plazo vence. Pueden funcionar aunque la ventana principal esté oculta.

### Actualizaciones

Abre **Ajustes → Buscar actualizaciones** y pulsa **Descargar e instalar** e **Instalar y reiniciar**. Tras actualizar se muestran una vez las novedades. Desde la 1.2.0 o anteriores, instala la versión nueva a mano.

En ventanas estrechas el menú lateral muestra solo iconos.

## 9. Tus datos y copias de seguridad

Los datos se guardan automáticamente en `krono_data.json`, junto al ejecutable. Si esa carpeta no permite escribir, la aplicación utiliza `%APPDATA%\com.krono.control` en Windows.

El indicador de la esquina inferior izquierda muestra si los datos se han guardado o si ha ocurrido un error de disco.

Para hacer una copia de seguridad:
1. Cierra completamente la aplicación.
2. Copia `krono_data.json` a un lugar seguro.
3. Mantén la copia en privado si contiene información personal.

Para restaurarla, cierra la aplicación y devuelve el archivo a la carpeta de datos.

El formato es compatible con la versión anterior basada en Tauri, por lo que quizá puedas reutilizar un `krono_data.json` antiguo.

## 10. Consejos

- La forma más rápida de registrar una falta es **Horario → Hoy**. La falta queda asociada a esa clase.
- Configura la duración real de tus clases (por ejemplo, 50 minutos) para que las faltas introducidas por clases se conviertan correctamente a horas.
- Consulta el margen restante en Faltas antes de decidir si faltar a una clase.
- Pulsa **Esc** para cerrar ventanas emergentes y **Enter** para aceptar.

## 11. Preguntas frecuentes

**¿Se borran mis datos al cerrar la aplicación?**  
No. Los cambios se guardan automáticamente.

**¿Necesita conexión a internet?**  
No. Solo se usa para buscar actualizaciones y sus novedades.

**¿Puedo cambiar el nombre “Módulos” o “Asignaturas”?**  
Sí. Cambia la etiqueta de las asignaturas en Ajustes.

**La aplicación no se abre al hacer doble clic.**  
Puede que ya esté ejecutándose en la bandeja del sistema. Ábrela desde el icono de la bandeja.

**¿Se repite una notificación que no he visto?**  
Cada aviso se envía una vez por tarea. Si cambias la fecha límite, se reactivan los avisos.
