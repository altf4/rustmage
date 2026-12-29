pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility::TAP_COLORLESS],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::DistinctNames(CountFilter::controlled(LAND_KIND)),
                7,
            ),
            event: &TriggerCondition::enters_you(EntryPredicate::SourceOr(&EntryPredicate::kinds(
                LAND_KIND,
            ))),
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(5258), 1)],
    )],
    ..CardRules::EMPTY
};
