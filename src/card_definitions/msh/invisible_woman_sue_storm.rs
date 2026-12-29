// Direct typed Oracle behavior; the batch event follows Oracle's one-or-more recipients.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CounterBatchPlacedByYou {
            kind: CounterKind::PlusOne,
            filter: CountFilter {
                subtype: Some("Hero"),
                other: true,
                ..CountFilter::controlled(0)
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may(1),
            Instruction::create_tokens(Card(5390), 1),
        ],
    }],
    ..CardRules::EMPTY
};
