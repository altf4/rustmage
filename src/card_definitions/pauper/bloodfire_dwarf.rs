pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::RED).with_self_sacrifice(),
        &[Instruction::damage_group(
            BattlefieldGroup::CREATURES_WITHOUT_FLYING,
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};
