pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfKicked,
        &[Instruction::create_tokens(Card::from_catalogue_id(5318), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::grow(Subject::Source, 2, 1)],
    )],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(0, &[ChoiceColor::White])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
