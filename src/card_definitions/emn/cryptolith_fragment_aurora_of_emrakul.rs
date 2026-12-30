pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility::tap(&[
        Instruction::AddMana(ManaProduction::any_color(1)),
        Instruction::LoseLife(PlayerSet::Each, AmountValue::Fixed(1)),
    ])],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::EachPlayerLifeAtMost(10),
            event: &TriggerCondition::YOUR_UPKEEP,
        },
        &[Instruction::TransformSource],
    )],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
