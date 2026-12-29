pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_FIRST_MAIN,
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Red,
            2,
        ))],
    )],
    extras: &CardExtras {
        adventure_identity: Some("Glóin the Mighty // Easy Pickings"),
        adventure_spell: Some(Card(5201)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
