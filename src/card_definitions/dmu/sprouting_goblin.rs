pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfKicked,
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::LandWithBasicLandType,
            1,
        ))],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::LAND)),
            ..ActivationCost::mana_and_tap(ManaCost::RED)
        },
        &[Instruction::draw(1)],
    )],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::GREEN),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
