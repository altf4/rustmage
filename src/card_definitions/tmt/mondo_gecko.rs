// Direct typed behavior from full Oracle and complete pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::ChooseSourceColorAndHexproof],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::Colors(CountFilter::controlled(0))),
        )],
    )],
    ..CardRules::EMPTY
};
