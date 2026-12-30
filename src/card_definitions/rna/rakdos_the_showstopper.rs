// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::FlipCoinsDestroyCreaturesExceptSubtypes(&["Demon", "Devil", "Imp"]),
    ])],
    ..CardRules::EMPTY
};
