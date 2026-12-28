// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(5302), 1)],
    }],
    extras: &CardExtras {
        adventure_spell: Some(Card(5550)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
