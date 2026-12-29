pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::exile_and_play_through_next_turn(2),
    ])],
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::Combination {
                mask: colors::ALL,
                amount: 2,
            },
            quality: &ManaQuality::restricted(ManaRestriction::CastFromExile),
        },
    )])],
    ..CardRules::EMPTY
};
