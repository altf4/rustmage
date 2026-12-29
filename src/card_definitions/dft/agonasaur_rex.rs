// Full Oracle and pinned XMage reviewed; typed costs, events and keyword contracts.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: TargetPlan::up_to(1, TargetRule::CreatureOrVehicle(CastRelation::Any)),
        program: &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::TRAMPLE.union(Keywords::INDESTRUCTIBLE),
            },
        ],
    }],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        2,
        &[ChoiceColor::Green],
    ))],
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
