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
                colored: [0, 0, 1, 0, 0, 0],
                ..DRAW.cost
            },
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[Instruction::RETURN_TO_HAND, Instruction::draw(1)],
            sorcery: true,
            ..DRAW
        },
    ],
    ..CardRules::EMPTY
};
