// Direct typed behavior, reviewed against the pinned M19 Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PermanentEntersYou {
            kinds: 0,
            nontoken: true,
            subtype: Some("Dragon"),
            include_source: false,
        },
        targets: TargetPlan::Single(TargetSpec::NONE),
        program: &[Instruction::create_tokens(Card(5288), 1)],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [0, 0, 0, 1, 0, 0],
            generic: 1,
            alternatives: &[],
            additional: None,
            mana_component: true,
            tap: false,
            sacrifice: false,
            exile_self: false,
            discard: false,
            life: 0,
            remove: None,
            loyalty: None,
        },
        targets: TargetPlan::Single(TargetSpec::NONE),
        program: &[Instruction::affect_group(
            &[BattlefieldFilter {
                subtype: Some("Dragon"),
                ..BattlefieldFilter::YOURS
            }],
            BattlefieldGroupEffect::Grow {
                power: 1,
                toughness: 0,
                amount: AmountValue::Fixed(1),
            },
        )],
        sorcery: false,
        once_per_turn: false,
    }],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
