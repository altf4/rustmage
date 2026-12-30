pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::EachPlayerSacrificesOneOfKindsElseDiscards(CREATURE_KIND | PLANESWALKER_KIND),
    ])],
    ..CardRules::EMPTY
};
