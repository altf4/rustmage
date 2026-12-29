// Direct typed behavior from complete pinned Oracle and XMage sources.
const LANDS: StatExpr = StatExpr {
    value: StatValue::CONTROLLER_LANDS,
    multiplier: 1,
    offset: 0,
};
const STATS: DynamicStats = DynamicStats {
    power: Some(LANDS),
    toughness: Some(LANDS),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::REACH
        .union(Keywords::VIGILANCE)
        .union(Keywords::TRAMPLE)
        .union(Keywords::HASTE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(STATS)],
    }],
    extras: &CardExtras {
        meld_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ReturnOwnedGraveyardLandsTapped,
    ])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green])),
        one(TargetRule::your_permanent(LAND_KIND)),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 4),
            Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                    base: Some((0, 0)),
                    keywords: Keywords::HASTE,
                    duration: AnimationDuration::Permanent,
                },
            ),
        ],
    )],
    deck_limit: None,
    ..CardRules::EMPTY
};
