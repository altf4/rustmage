const fn permanent(kinds: u16) -> TargetSpec {
    TargetSpec {
        rule: object(kinds),
        min: 0,
        max: 1,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            permanent(16),
            permanent(1),
            permanent(32),
            permanent(64),
            permanent(2),
        ]),
        &[Instruction::ExileTargetsReplaceWithSharedTypes],
    ),
    ..CardRules::EMPTY
};
