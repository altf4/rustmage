pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(1)),
            &[Instruction::AddMana(ManaProduction::Choice {
                mask: colors::WHITE | colors::RED,
                amount: 1,
            })],
        ),
    ],
    ..CardRules::EMPTY
};
