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
                colored: [1, 0, 0, 0, 0, 0],
                ..DRAW.cost
            },
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[
                Instruction::grow(Subject::Targets, 2, 2),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::FLYING,
                },
                Instruction::draw(1),
            ],
            sorcery: true,
            ..DRAW
        },
    ],
    ..CardRules::EMPTY
};
