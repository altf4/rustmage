pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::CreatureCardsEnterAnyGraveyard),
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(5296), 1)],
    }],
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileSelfInsteadOfGraveyard),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
