// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            object(CREATURE_KIND | ARTIFACT_KIND | PLANESWALKER_KIND),
            TargetRule::OPPONENT,
        ])),
        &[Instruction::RemoveUpToTargetCounters(5)],
    ),
    ..CardRules::EMPTY
};
