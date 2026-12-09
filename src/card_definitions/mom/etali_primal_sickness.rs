// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(11, 11),
    deck_limit: None,
    keywords: Keywords::TRAMPLE.union(Keywords::INDESTRUCTIBLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutPlayerCountersScaled {
            players: PlayerSet::DamagedPlayer,
            kind: PlayerCounterKind::Poison,
            amount: AmountValue::DamageEventAmount,
        }],
    }],
    ..CardRules::EMPTY
};
