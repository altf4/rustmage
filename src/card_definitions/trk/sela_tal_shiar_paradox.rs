// Complete Oracle behavior, checked against pinned XMage or official release notes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::up_to(1, TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[Instruction::EXILE],
        },
        TriggeredAbility {
            condition: TriggerCondition::CardsLeaveGraveyard(0),
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tapped_tokens(Card(6012), 1)],
        },
    ],
    ..CardRules::EMPTY
};
