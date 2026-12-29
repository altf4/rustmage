// Direct typed behavior from the complete paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::PROWESS],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::RED).with_self_sacrifice(),
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[Instruction::damage_amount(AmountValue::SourcePower)],
    )],
    ..CardRules::EMPTY
};
