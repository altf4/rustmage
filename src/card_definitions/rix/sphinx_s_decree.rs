pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ProhibitSpellKindsOnNextOwnTurn {
            players: PlayerSet::Opponent,
            kinds: INSTANT_OR_SORCERY,
        }],
    ),
    ..CardRules::EMPTY
};
