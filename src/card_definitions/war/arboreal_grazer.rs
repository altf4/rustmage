pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::enters(&[Instruction::MayPutHandLand {
        tapped: true,
        skip: 0,
    }])],
    ..CardRules::EMPTY
};
