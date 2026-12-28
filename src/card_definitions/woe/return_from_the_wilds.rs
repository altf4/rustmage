// Direct typed behavior from the paired Oracle and pinned XMage sources.
const SEARCH: Instruction =
    Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true));

const HUMAN: Instruction = Instruction::create_tokens(Card::from_catalogue_id(5254), 1);

const FOOD: Instruction = Instruction::create_tokens(Card::from_catalogue_id(5246), 1);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Put a basic land from your library onto the battlefield tapped, then shuffle. Create a 1/1 white Human creature token.",
            targets: TargetPlan::NONE,
            program: &[SEARCH, HUMAN],
        },
        SpellMode {
            text: "Put a basic land from your library onto the battlefield tapped, then shuffle. Create a Food token.",
            targets: TargetPlan::NONE,
            program: &[SEARCH, FOOD],
        },
        SpellMode {
            text: "Create a 1/1 white Human creature token, then create a Food token.",
            targets: TargetPlan::NONE,
            program: &[HUMAN, FOOD],
        },
    ]),
    mode_counts: Some(&[2; 3]),
    ..CardRules::EMPTY
};
