// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::affect_group(
                BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Each,
                    kinds: CREATURE_KIND | ARTIFACT_KIND,
                },
                BattlefieldGroupEffect::Destroy,
            ),
            Instruction::EndTurn,
        ],
    ),
    ..CardRules::EMPTY
};
