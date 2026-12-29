pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::attacks(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::Choice {
                mask: colors::RED | colors::GREEN,
                amount: 1,
            },
            quality: &ManaQuality::THROUGH_TURN,
        },
    )])],
    extras: &CardExtras {
        bound_face: Some(DayNight::Day),
        ..CardExtras::TRANSFORMING
    },
    ..CardRules::EMPTY
};
