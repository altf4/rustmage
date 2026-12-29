pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersFromGraveyard,
        &[Instruction::lose_life(2)],
    )],
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::BLUE | colors::BLACK | colors::RED },
    >()],
    extras: &CardExtras {
        mayhem_land: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
