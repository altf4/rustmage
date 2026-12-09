pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PermanentEntersYou {
            kinds: 0,
            nontoken: false,
            subtype: Some("Phyrexian"),
            include_source: true,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensEnteringWithCounters {
            token: Card::from_catalogue_id(6068),
            amount: 1,
            kind: CounterKind::PlusOne,
            counters: AmountValue::Fixed(2),
        }],
    }],
    ..CardRules::EMPTY
};
