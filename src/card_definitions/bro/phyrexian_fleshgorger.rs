pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 5),
    keywords: Keywords::MENACE.union(Keywords::LIFELINK),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::IntrinsicKeywords(
            Keywords::MENACE.union(Keywords::LIFELINK),
        )],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Ward,
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterUnlessPayCosts {
            subject: CounterSubject::Related,
            costs: &[ResolutionCost {
                life: Some(AmountValue::SourcePower),
                ..ResolutionCost::FREE
            }],
            exile: false,
        }],
    }],
    extras: &CardExtras {
        prototype: Some(Card::from_catalogue_id(6958)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
