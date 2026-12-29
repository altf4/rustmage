pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    keywords: Keywords::VIGILANCE,
    triggers: &[
        TriggeredAbility::ward::<4>(),
        TriggeredAbility::dies(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::colorless(8),
            quality: &ManaQuality::THROUGH_TURN,
        })]),
    ],
    ..CardRules::EMPTY
};
