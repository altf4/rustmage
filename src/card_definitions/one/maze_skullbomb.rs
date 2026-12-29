const DRAW: ActivatedAbility = ActivatedAbility::untargeted(
    ActivationCost {
        sacrifice: true,
        ..ActivationCost::mana(generic(1))
    },
    &[Instruction::draw(1)],
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        DRAW,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                colored: [0, 0, 0, 0, 1, 0],
                ..DRAW.cost
            },
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[
                Instruction::grow(Subject::Targets, 3, 3),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::TRAMPLE,
                },
                Instruction::draw(1),
            ],
            sorcery: true,
            ..DRAW
        },
    ],
    ..CardRules::EMPTY
};
