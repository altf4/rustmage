// Direct typed behavior from complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EACH_BEGINNING_OF_COMBAT,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(2),
            },
            Instruction::Tap(Subject::Source),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
    }],
    ..CardRules::EMPTY
};
