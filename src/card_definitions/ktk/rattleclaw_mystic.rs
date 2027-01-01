pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::GREEN | colors::BLUE | colors::RED },
    >()],
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: generic(2),
            megamorph: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTurnedFaceUp,
        &[Instruction::AddMana(ManaProduction::Fixed([
            0, 1, 0, 1, 1, 0,
        ]))],
    )],
    ..CardRules::EMPTY
};
