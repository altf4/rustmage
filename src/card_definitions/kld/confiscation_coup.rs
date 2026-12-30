pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::permanent(
            ARTIFACT_KIND | CREATURE_KIND,
            TargetRelation::Any,
        )),
        &[
            Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Controller,
                kind: PlayerCounterKind::Energy,
                amount: AmountValue::Fixed(4),
            },
            Instruction::MayPayScaledPlayerCounters {
                kind: PlayerCounterKind::Energy,
                amount: AmountValue::TargetPermanentManaValue(0),
                skip: 1,
            },
            Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Controller,
            },
        ],
    ),
    ..CardRules::EMPTY
};
