pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::tap_mana(
            ManaRecipients::ControlledTokens(1),
            ManaProduction::any_color(1),
        )],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CardsLeaveGraveyardKinds(1),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::create_tokens(Card(5682), 1),
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_PERMANENTS,
                predicates: &[TargetPredicate::Subtype("Plant")],
                effect: BattlefieldGroupEffect::AddCounters {
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::Fixed(1),
                    remember: false,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
