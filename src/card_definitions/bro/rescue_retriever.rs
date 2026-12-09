const SHIELD: ReplacementSpec = ReplacementSpec::PreventDamageToOtherAttackingSubtype("Soldier");
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutOtherPermanentGroupCounters {
            filters: &[BattlefieldFilter {
                kinds: 0,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: Some("Soldier"),
                max_mana: u32::MAX,
            }],
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, SHIELD)],
    }],
    extras: &CardExtras {
        replacement_effects: &[SHIELD],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
