// Entry destruction is independent of the hand cycling ability and crew activation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::REACH.union(Keywords::MENACE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object(ObjectTarget {
            nonland: true,
            max_mana: 4,
            ..ObjectTarget::OPPONENTS
        })),
        program: &[Instruction::DESTROY],
    }],
    activated: &[
        ActivatedAbility::crew::<3>(),
        ActivatedAbility::cycling(generic(2)),
    ],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 6,
            toughness: 5,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
