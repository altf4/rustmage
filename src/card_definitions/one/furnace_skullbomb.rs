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
                colored: [0, 0, 0, 1, 0, 0],
                ..DRAW.cost
            },
            targets: one(TargetRule::your_permanent(CREATURE_KIND | ARTIFACT_KIND)),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::Oil, 2),
                Instruction::draw(1),
            ],
            sorcery: true,
            ..DRAW
        },
    ],
    ..CardRules::EMPTY
};
