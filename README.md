# CiberPago: sistema para un cibercafé con Solana

Aplicación web para cobrar renta de computadoras y servicios de un ciber. Montos en pesos mexicanos (MXN) y pagos en Solana **devnet** (sin dinero real). Proyecto escolar de demostración.

## Funciones
- Control de 6 computadoras con tiempo de uso
- Cobro por bloques de 15 minutos con tarifa configurable
- Impresiones, copias y escaneos (precios de ejemplo)
- Ticket y cobro con QR (Solana Pay) o Phantom
- Verificación del pago e historial

## Tecnologías
HTML, CSS, JavaScript, `@solana/web3.js`, `qrcodejs`, Rust y Anchor.

## Programa en Solana
`programa/lib.rs` contiene la instrucción `cobrar`, que transfiere el pago y emite el evento `TicketPagado`. La página la usa con Phantom cuando `PROGRAM_ID` está configurado en `index.html`. El QR hace una transferencia directa.

## Uso
1. En Phantom activa Testnet Mode y elige Solana Devnet.
2. En Configuración pega la wallet receptora (debe tener algo de SOL de prueba).
3. Inicia o termina una computadora, agrega servicios y cobra desde otra cuenta.

## Limitaciones
Prototipo: los datos se guardan solo en el navegador, no bloquea equipos reales y un cobro pendiente se pierde al recargar.
