const CREATE: Instruction = Instruction::create_tokens(Card(5612), 1);
const DESTROY: ManaCost = ManaCost {
    colored: [0, 0, 1, 0, 0, 0],
    generic: 2,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy a creature",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Create a Mercenary",
            targets: TargetPlan::NONE,
            program: &[CREATE],
        },
        SpellMode {
            text: "Destroy a creature and create a Mercenary",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::Destroy, CREATE],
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
