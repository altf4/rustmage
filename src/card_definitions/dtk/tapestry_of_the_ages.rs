pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::NoncreatureSpellsCastThisTurn, 1),
        ..ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(2)),
            &[Instruction::draw(1)],
        )
    }],
    ..CardRules::EMPTY
};
