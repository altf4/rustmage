// Direct typed behavior from the complete paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: 1,
            tapped: true,
            ..ObjectTarget::OPPONENTS
        })),
        program: &[Instruction::May { skip: 1 }, Instruction::ReturnToHand],
    }],
    extras: &CardExtras {
        flash_surcharge: Some(generic(2)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
