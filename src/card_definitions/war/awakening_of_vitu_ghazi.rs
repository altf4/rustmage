pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 2,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 9,
            },
            Instruction::AnimateTargetsAsNamedLegendary {
                name: "Vitu-Ghazi",
                spec: AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                    base: Some((0, 0)),
                    keywords: Keywords::HASTE,
                    duration: AnimationDuration::Permanent,
                },
            },
        ],
    ),
    ..CardRules::EMPTY
};
