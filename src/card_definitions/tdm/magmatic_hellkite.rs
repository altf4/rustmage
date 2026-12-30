// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::opposing_permanent(LAND_KIND),
            predicate: &TargetPredicate::Nonbasic,
        }),
        program: &[
            Instruction::DESTROY,
            Instruction::SearchWithEntryCounters {
                player: PlayerSet::TargetController,
                spec: SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true),
                amounts: &[(CounterKind::Stun, 1)],
            },
        ],
    }],
    ..CardRules::EMPTY
};
