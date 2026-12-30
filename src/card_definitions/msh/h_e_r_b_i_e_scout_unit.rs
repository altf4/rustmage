pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::draw(1),
        Instruction::MayPutHandLand {
            tapped: true,
            skip: 0,
        },
    ])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
