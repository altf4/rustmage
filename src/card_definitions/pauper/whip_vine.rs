pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            generic: 0,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: false,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            },
            predicate: &TargetPredicate::BlockedBySource,
        }),
        program: &[
            Instruction::Tap(Subject::Targets),
            Instruction::PreventTargetControllerUntapWhileSourceTapped,
        ],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    keywords: Keywords::DEFENDER.union(Keywords::REACH),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MaySkipOwnUntap],
    }],
    ..CardRules::EMPTY
};
