const CREATE: Instruction = Instruction::create_tokens(Card(5612), 1);
const DESTROY: ManaCost = ManaCost::with_symbols(2, &[ChoiceColor::Black]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy a creature",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::DESTROY],
        },
        SpellMode::untargeted("Create a Mercenary", &[CREATE]),
        SpellMode {
            text: "Destroy a creature and create a Mercenary",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::DESTROY, CREATE],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    mode_costs: Some(&[
        DESTROY,
        generic(1),
        ManaCost {
            generic: 3,
            ..DESTROY
        },
    ]),
    ..CardRules::EMPTY
};
