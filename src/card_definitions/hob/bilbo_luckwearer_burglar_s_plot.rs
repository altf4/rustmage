// Full pinned Oracle and XMage; both ordinary combat and Adventure are complete.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::CANT_BE_BLOCKED,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1), Instruction::discard(1)],
    }],
    extras: &CardExtras {
        adventure_identity: Some("Bilbo, Luckwearer // Burglar's Plot"),
        adventure_spell: Some(Card(5419)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
