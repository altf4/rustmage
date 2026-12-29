pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::ARTIFACT_OR_CREATURE)),
    aura: Some(AuraSpec {
        kinds: CREATURE_KIND | ARTIFACT_KIND,
        relation: CastRelation::Any,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Attached,
            kind: CounterKind::PlusOne,
            amount: AmountValue::ChosenX,
        }],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Base,
        fragments: &[StaticAbilityFragment::AttachedCreatureBase(1, 1)],
    }],
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
