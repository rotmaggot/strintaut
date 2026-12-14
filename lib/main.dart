import 'package:material_ui/material_ui.dart';

import 'bridge_generated/frb_generated.dart';

import 'bridge_generated/api.dart';

void main() async {
  // Rust engine initialization
  await RustLib.init();
  runApp(const MyApp());
}

class MyApp extends StatelessWidget {
  const MyApp({super.key});
  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      home: Scaffold(
        appBar: AppBar(title: const Text('Strintaut')),
        body: Center(child: Text(testConnection())),
      ),
    );
  }
}
