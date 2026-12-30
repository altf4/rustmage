const SPIDER_OR_LEGENDARY_CREATURE: &[ControlledPermanentFilter] = &[
    ControlledPermanentFilter {
        subtype: Some("Spider"),
        ..ControlledPermanentFilter::ANY
    },
    ControlledPermanentFilter {
        all_kinds: CREATURE_KIND,
        legendary: true,
        ..ControlledPermanentFilter::ANY
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FIRST_STRIKE.union(Keywords::HASTE),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(2)),
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::HEXPROOF,
            },
            Instruction::SetColors {
                subject: Subject::Source,
                colors: ColorValue::Fixed(0),
                duration: AnimationDuration::EndOfTurn,
            },
        ],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YouAttack,
        &[Instruction::affect_group(
            BattlefieldGroup::ControlledPermanents(SPIDER_OR_LEGENDARY_CREATURE),
            BattlefieldGroupEffect::DoubleEachCounter,
        )],
    )],
    ..CardRules::EMPTY
};
