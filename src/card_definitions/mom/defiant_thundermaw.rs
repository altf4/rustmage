// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    deck_limit: None,
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeAttacks {
            subtype: "Dragon",
            exclude: false,
        },
        targets: one(TargetRule::Any),
        program: &[Instruction::DamageByObject {
            actor: DamageActor::Event(AmountValue::Fixed(2)),
            players: None,
        }],
    }],
    ..CardRules::EMPTY
};
