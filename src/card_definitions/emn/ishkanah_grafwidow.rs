pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
            event: &TriggerCondition::SelfEnters,
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(8115), 3)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(6, &[ChoiceColor::Black])),
        one(TargetRule::OPPONENT),
        &[Instruction::LoseLife(
            PlayerSet::Targeted,
            AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Spider"),
                ..CountFilter::controlled(0)
            })),
        )],
    )],
    ..CardRules::EMPTY
};
