const SHIELD: ReplacementSpec = ReplacementSpec::PreventDamageToOtherAttackingSubtype("Soldier");
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::AffectBattlefieldGroup {
            filters: &[BattlefieldFilter {
                subtype: Some("Soldier"),
                ..BattlefieldFilter::YOURS
            }],
            predicates: &[TargetPredicate::OtherThanSource],
            effect: BattlefieldGroupEffect::AddCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(1),
            },
        }],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, SHIELD)],
    }],
    ..CardRules::EMPTY
};
