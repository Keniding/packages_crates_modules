use crate::garden::vegetables::Asparagus;

mod garden;

fn main() {
    let plant = Asparagus {};
    println!("I'm growing {:?}", plant);
}

/*
Paquetes, cajas y módulos
A medida que escriba programas grandes, organizar su código será cada vez más importante. Al agrupar las funciones relacionadas y separar el código con características distintivas, tendrá claro dónde encontrar el código que implementa una característica específica y dónde modificar su funcionamiento.

Los programas que hemos escrito hasta ahora se encuentran en un módulo dentro de un archivo. A medida que un proyecto crece, conviene organizar el código dividiéndolo en varios módulos y luego en varios archivos. Un paquete puede contener varios contenedores binarios y, opcionalmente, un contenedor de biblioteca. A medida que un paquete crece, se pueden extraer partes en contenedores separados que se convierten en dependencias externas. Este capítulo abarca todas estas técnicas. Para proyectos muy grandes que comprenden un conjunto de paquetes interrelacionados que evolucionan juntos, Cargo proporciona espacios de trabajo, que abordaremos en "Espacios de trabajo de Cargo" en el Capítulo 14.

También hablaremos sobre la encapsulación de detalles de implementación, lo que permite reutilizar el código a un nivel superior: una vez implementada una operación, otro código puede llamar al tuyo a través de su interfaz pública sin necesidad de conocer su funcionamiento. La forma en que escribes código define qué partes son públicas para que las use otro código y qué partes son detalles de implementación privados que te reserva el derecho de modificar. Esta es otra forma de limitar la cantidad de detalles que debes recordar.

Un concepto relacionado es el ámbito: el contexto anidado en el que se escribe el código tiene un conjunto de nombres definidos como "dentro del ámbito". Al leer, escribir y compilar código, los programadores y compiladores necesitan saber si un nombre en un punto específico se refiere a una variable, función, estructura, enumeración, módulo, constante u otro elemento, y qué significa dicho elemento. Se pueden crear ámbitos y cambiar los nombres que están dentro o fuera del ámbito. No se pueden tener dos elementos con el mismo nombre en el mismo ámbito; existen herramientas para resolver conflictos de nombres.

Rust cuenta con diversas funciones que permiten gestionar la organización del código, incluyendo qué detalles se exponen, cuáles son privados y qué nombres se incluyen en cada ámbito de los programas. Estas funciones, a veces denominadas colectivamente como el sistema de módulos , incluyen:

Paquetes : una función de Cargo que te permite construir, probar y compartir cajas
Cajas : Un árbol de módulos que produce una biblioteca o un ejecutable
Módulos y uso : Le permiten controlar la organización, el alcance y la privacidad de las rutas.
Rutas : una forma de nombrar un elemento, como una estructura, una función o un módulo.
En este capítulo, cubriremos todas estas funciones, analizaremos cómo interactúan y explicaremos cómo usarlas para gestionar el alcance. Al finalizar, comprenderás a fondo el sistema de módulos y podrás trabajar con alcances como un experto.
 */

/*
Paquetes y cajas
Las primeras partes del sistema de módulos que cubriremos son los paquetes y las cajas

Un crate es la cantidad mínima de código que el compilador de Rust considera a la vez. Incluso si se ejecuta rustcen lugar de cargopasar un solo archivo de código fuente (como hicimos en "Fundamentos de la programación en Rust" en el Capítulo 1), el compilador considera ese archivo como un crate. Los crates pueden contener módulos, y estos pueden estar definidos en otros archivos que se compilan con el crate, como veremos en las siguientes secciones.

Un crate puede presentarse en dos formas: crate binario o crate de biblioteca. Los crates binarios son programas que se pueden compilar en un ejecutable que se puede ejecutar, como un programa de línea de comandos o un servidor. Cada uno debe tener una función llamada mainque define qué sucede cuando se ejecuta el ejecutable. Todos los crates que hemos creado hasta ahora han sido crates binarios.

Las cajas de biblioteca no tienen una mainfunción ni se compilan en un ejecutable. En cambio, definen funcionalidades que se comparten con múltiples proyectos. Por ejemplo, la randcaja que usamos en el Capítulo 2 proporciona una funcionalidad que genera números aleatorios. La mayoría de las veces, cuando los rustáceos dicen "caja", se refieren a una caja de biblioteca, y usan "caja" indistintamente con el concepto general de programación de "biblioteca".

La raíz del cajón es un archivo fuente desde el cual se inicia el compilador de Rust y constituye el módulo raíz de su cajón (explicaremos los módulos en profundidad en “Controlar el alcance y la privacidad con módulos” ).

Un paquete es un conjunto de uno o más crates que proporciona un conjunto de funcionalidades. Un paquete contiene un archivo Cargo.toml que describe cómo compilar dichos crates. Cargo es, en realidad, un paquete que contiene el crate binario para la herramienta de línea de comandos que has estado usando para compilar tu código. El paquete Cargo también contiene un crate de biblioteca del que depende el crate binario. Otros proyectos pueden depender del crate de biblioteca Cargo para usar la misma lógica que la herramienta de línea de comandos Cargo.

Un paquete puede contener tantos contenedores binarios como se desee, pero como máximo solo un contenedor de biblioteca. Un paquete debe contener al menos un contenedor, ya sea de biblioteca o de binarios.

Veamos qué sucede al crear un paquete. Primero, introducimos el comando cargo new my-project:

$ cargo new my-project
     Created binary (application) `my-project` package
$ ls my-project
Cargo.toml
src
$ ls my-project/src
main.rs
Después de ejecutar cargo new my-project, usamos lspara ver qué crea Cargo. En el directorio my-project , hay un archivo Cargo.toml que nos proporciona un paquete. También hay un directorio src que contiene main.rs. Abra Cargo.toml en su editor de texto y observe que no se menciona src/main.rs . Cargo sigue la convención de que src/main.rs es la raíz de un cajón binario con el mismo nombre que el paquete. Asimismo, Cargo sabe que si el directorio del paquete contiene src/lib.rs , el paquete contiene un cajón de biblioteca con el mismo nombre, y src/lib.rs es su raíz. Cargo pasa los archivos raíz de este cajón a [nombre del paquete] para rustccompilar la biblioteca o el binario.

Aquí tenemos un paquete que solo contiene src/main.rs , lo que significa que solo contiene un contenedor binario llamado my-project. Si un paquete contiene src/main.rs y src/lib.rs , tiene dos contenedores: un binario y una biblioteca, ambos con el mismo nombre que el paquete. Un paquete puede tener varios contenedores binarios colocando los archivos en el directorio src/bin : cada archivo será un contenedor binario independiente.
 */

/*
Controlar el alcance y la privacidad con módulos
En esta sección, hablaremos sobre los módulos y otras partes del sistema de módulos, como las rutas , que permiten nombrar elementos; la usepalabra clave que incluye una ruta en el ámbito; y la pubpalabra clave para hacer públicos los elementos. También analizaremos la aspalabra clave, los paquetes externos y el operador glob.

Hoja de referencia de módulos
Antes de entrar en los detalles de los módulos y las rutas, aquí proporcionamos una referencia rápida sobre cómo funcionan los módulos, las rutas, la usepalabra clave y la pubpalabra clave en el compilador, y cómo la mayoría de los desarrolladores organizan su código. Repasaremos ejemplos de cada una de estas reglas a lo largo de este capítulo, pero este es un buen lugar para consultar como recordatorio de cómo funcionan los módulos

Comenzar desde la raíz del cajón : al compilar un cajón, el compilador primero busca en el archivo raíz del cajón (normalmente src/lib.rs para un cajón de biblioteca y src/main.rs para un cajón binario) el código para compilar.
Declaración de módulos : En el archivo raíz del crate, puedes declarar nuevos módulos; por ejemplo, declaras un módulo "garden" con mod garden;. El compilador buscará el código del módulo en estos lugares:
En línea, dentro de llaves que reemplazan el punto y coma que siguemod garden
En el archivo src/garden.rs
En el archivo src/garden/mod.rs
Declaración de submódulos : Se pueden declarar submódulos en cualquier archivo que no sea la raíz del crate. Por ejemplo, se podría declarar mod vegetables;en src/garden.rs . El compilador buscará el código del submódulo en el directorio del módulo padre en estos lugares:
En línea, directamente después de mod vegetables, dentro de llaves en lugar del punto y coma
En el archivo src/garden/vegetables.rs
En el archivo src/garden/vegetables/mod.rs
Rutas de acceso al código en módulos : Una vez que un módulo forma parte de tu crate, puedes acceder a su código desde cualquier otro lugar del mismo crate, siempre que las reglas de privacidad lo permitan, utilizando la ruta al código. Por ejemplo, un Asparagustipo en el módulo "hortalizas" se encontraría en crate::garden::vegetables::Asparagus.
Privado vs. público : El código de un módulo es privado de sus módulos principales por defecto. Para que un módulo sea público, declárelo con pub mod en lugar de mod. Para que los elementos de un módulo público también sean públicos, use pubantes de sus declaraciones.
La usepalabra clave : Dentro de un ámbito, la usepalabra clave crea accesos directos a elementos para reducir la repetición de rutas largas. En cualquier ámbito que pueda hacer referencia a crate::garden::vegetables::Asparagus, se puede crear un acceso directo con use crate::garden::vegetables::Asparagus;, y a partir de entonces solo se necesita escribir Asparaguspara usar ese tipo en el ámbito.
Aquí, creamos un contenedor binario llamado "backyard" backyardque ilustra estas reglas. El directorio del contenedor, también llamado "backyard" , contiene los siguientes archivos y directorios:

backyard
├── Cargo.lock
├── Cargo.toml
└── src
    ├── garden
    │   └── vegetables.rs
    ├── garden.rs
    └── main.rs
El archivo raíz del cajón en este caso es src/main.rs y contiene:

Nombre de archivo: src/main.rs
use crate::garden::vegetables::Asparagus;

pub mod garden;

fn main() {
    let plant = Asparagus {};
    println!("I'm growing {plant:?}!");
}
La pub mod garden;línea le indica al compilador que incluya el código que encuentre en src/garden.rs , que es:

Nombre de archivo: src/garden.rs
pub mod vegetables;
Aquí, pub mod vegetables;significa que el código en src/garden/vegetables.rs también está incluido. Ese código es:

#[derive(Debug)]
pub struct Asparagus {}
¡Ahora entremos en detalles sobre estas reglas y demostrémoslas en acción!

Agrupación de código relacionado en módulos
Los módulos nos permiten organizar el código dentro de un contenedor para facilitar su lectura y reutilización. También nos permiten controlar la privacidad de los elementos, ya que el código dentro de un módulo es privado por defecto. Los elementos privados son detalles de implementación interna que no están disponibles para uso externo. Podemos optar por hacer públicos los módulos y sus elementos, lo que los expone para que código externo pueda usarlos y depender de ellos.

Por ejemplo, escribamos una biblioteca que proporcione la funcionalidad de un restaurante. Definiremos las firmas de las funciones, pero dejaremos sus cuerpos vacíos para centrarnos en la organización del código en lugar de en la implementación del restaurante.

En la industria restaurantera, algunas partes del restaurante se denominan sala y otras, cocina. La sala es donde se encuentran los clientes; esto abarca donde los anfitriones los sientan, los camareros toman los pedidos y los pagos, y los bármanes preparan las bebidas. La cocina es donde los chefs y cocineros trabajan en la cocina, los lavaplatos limpian y los gerentes realizan las tareas administrativas.

Para estructurar nuestro crate de esta manera, podemos organizar sus funciones en módulos anidados. Crea una nueva biblioteca llamada restaurantmediante la ejecución de cargo new restaurant --lib. Luego, introduce el código del Listado 7-1 en src/lib.rs para definir algunos módulos y firmas de funciones; este código es la sección de front-of-house.

Nombre de archivo: src/lib.rs
mod front_of_house {
    mod hosting {
        fn add_to_waitlist() {}

        fn seat_at_table() {}
    }

    mod serving {
        fn take_order() {}

        fn serve_order() {}

        fn take_payment() {}
    }
}
Listado 7-1 : Un front_of_housemódulo que contiene otros módulos que a su vez contienen funciones
Definimos un módulo con la modpalabra clave seguida de su nombre (en este caso, front_of_house). El cuerpo del módulo se coloca entre llaves. Dentro de los módulos, podemos colocar otros módulos, como en este caso con los módulos hostingy serving. Los módulos también pueden contener definiciones de otros elementos, como estructuras, enumeraciones, constantes, rasgos y, como en el Listado 7-1, funciones.

Al usar módulos, podemos agrupar definiciones relacionadas y explicar por qué están relacionadas. Los programadores que usan este código pueden navegar por él según los grupos en lugar de tener que leer todas las definiciones, lo que facilita encontrar las relevantes. Los programadores que añadan nuevas funcionalidades a este código sabrán dónde colocarlo para mantener el programa organizado.

Anteriormente, mencionamos que src/main.rs y src/lib.rs se denominan raíces de crate _. Su nombre se debe a que el contenido de cualquiera de estos dos archivos forma un módulo cuyo nombre se encuentra crateen la raíz de la estructura de módulos del crate, conocida como árbol de módulos .

El listado 7-2 muestra el árbol de módulos para la estructura del listado 7-1.

crate
 └── front_of_house
     ├── hosting
     │   ├── add_to_waitlist
     │   └── seat_at_table
     └── serving
         ├── take_order
         ├── serve_order
         └── take_payment
Listado 7-2 : El árbol de módulos para el código del Listado 7-1
Este árbol muestra cómo algunos módulos se anidan dentro de otros; por ejemplo, hostingse anida dentro de front_of_house. El árbol también muestra que algunos módulos son hermanos , lo que significa que están definidos en el mismo módulo; hostingy servingson hermanos definidos dentro de front_of_house. Si el módulo A está contenido dentro del módulo B, decimos que el módulo A es hijo del módulo B y que el módulo B es padre del módulo A. Observe que todo el árbol de módulos tiene su raíz en el módulo implícito llamado crate.

El árbol de módulos podría recordarte al árbol de directorios del sistema de archivos de tu ordenador; ¡es una comparación muy acertada! Al igual que los directorios en un sistema de archivos, se usan módulos para organizar el código. Y, al igual que los archivos en un directorio, necesitamos una forma de encontrar nuestros módulos.
 */