const GNOME: Card = Card::from_catalogue_id(5267);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeAttacks {
            subtype: "Gnome",
            exclude: true,
            one_or_more: true,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::CreateTokensAttacking {
                token: GNOME,
                amount: AmountValue::SourceCounterQuantity(CounterKind::PlusOne),
                tapped: true,
            },
        ],
    }],
    ..CardRules::EMPTY
};
