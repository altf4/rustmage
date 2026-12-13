pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::Ward),
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterUnlessPay {
            cost: generic(1),
            subject: CounterSubject::Related,
            exile: false,
            unpaid_skip: 0,
        }],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledPermanentWard {
            filter: ControlledPermanentFilter {
                all_kinds: 0,
                legendary: false,
                subtype: Some("Dragon"),
            },
            other: false,
            ability: 0,
        }],
    }],
    extras: &CardExtras {
        entry_reveal_counter: Some(("Dragon", CounterKind::PlusOne)),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
