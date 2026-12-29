const SLIME: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::CreaturesWithoutSubtypeWithCounter {
        subtype: "Horror",
        counter: CounterKind::Slime,
    },
    condition: None,
    power: Some(LiveStatValue::Fixed(2)),
    toughness: Some(LiveStatValue::Fixed(2)),
    bonus_power: 0,
    bonus_toughness: 0,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::up_to(1, TargetRule::OTHER_CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::Slime,
            1,
        )],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::RemoveLiveAbilities(SLIME),
            StaticAbilityFragment::LiveBase(0, SLIME),
        ],
    }],
    extras: &CardExtras {
        live_static_effects: &[SLIME],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
