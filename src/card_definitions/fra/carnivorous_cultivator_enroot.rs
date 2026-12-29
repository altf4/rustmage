// Direct typed behavior from the pinned Oracle and XMage source.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: one(TargetRule::in_your_graveyard(2)),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    extras: &CardExtras {
        enters_prepared: true,
        prepared_spell: Some(Card(5424)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
