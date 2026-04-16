use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Produto {
    id: u32,
    nome: String,
    categoria: String,
    preco: f64,
}

struct SistemaBusca {
    produtos: HashMap<u32, Produto>,
    indice_nome: HashMap<String, Vec<u32>>,
    indice_categoria: HashMap<String, Vec<u32>>,
}

impl SistemaBusca {
    fn novo() -> Self {
        Self {
            produtos: HashMap::new(),
            indice_nome: HashMap::new(),
            indice_categoria: HashMap::new(),
        }
    }

    fn adicionar_produto(&mut self, produto: Produto) {
        let id = produto.id;
        let nome = produto.nome.to_lowercase();
        let categoria = produto.categoria.to_lowercase();

        self.indice_nome.entry(nome).or_default().push(id);
        self.indice_categoria.entry(categoria).or_default().push(id);
        self.produtos.insert(id, produto);
    }

    fn buscar_por_nome(&self, nome: &str) -> Vec<&Produto> {
        let chave = nome.to_lowercase();
        self.indice_nome
            .get(&chave)
            .map(|ids| ids.iter().filter_map(|id| self.produtos.get(id)).collect())
            .unwrap_or_default()
    }

    fn buscar_por_categoria(&self, categoria: &str) -> Vec<&Produto> {
        let chave = categoria.to_lowercase();
        self.indice_categoria
            .get(&chave)
            .map(|ids| ids.iter().filter_map(|id| self.produtos.get(id)).collect())
            .unwrap_or_default()
    }
}

fn main() {
    let mut sistema = SistemaBusca::novo();

    sistema.adicionar_produto(Produto {
        id: 1,
        nome: "Notebook Dell".to_string(),
        categoria: "Eletrônicos".to_string(),
        preco: 3500.0,
    });

    sistema.adicionar_produto(Produto {
        id: 2,
        nome: "Mouse Gamer".to_string(),
        categoria: "Eletrônicos".to_string(),
        preco: 150.0,
    });

    println!("Busca por nome:");
    for produto in sistema.buscar_por_nome("Notebook Dell") {
        println!("{:?}", produto);
    }

    println!("\nBusca por categoria:");
    for produto in sistema.buscar_por_categoria("Eletrônicos") {
        println!("{:?}", produto);
    }
}
