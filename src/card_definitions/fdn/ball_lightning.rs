pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::Any,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::Single(TargetSpec::NONE),
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::Sacrifice,
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                source_only: true,
                ..SacrificeFilter::CREATURE
            },
            amount: 1,
            optional_skip: None,
        }],
    }],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::HASTE.union(Keywords::TRAMPLE),
    ..CardRules::EMPTY
};
