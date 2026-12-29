pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::scry(2)])],
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(generic(1)),
            &[Instruction::AddMana(ManaProduction::Choice {
                mask: colors::WHITE | colors::BLACK | colors::RED,
                amount: 1,
            })],
        )
    }],
    ..CardRules::EMPTY
};
