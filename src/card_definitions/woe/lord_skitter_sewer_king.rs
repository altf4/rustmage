// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Rat"])),
            targets: TargetPlan::up_to(1, TargetRule::graveyard(0, TargetRelation::Opponent)),
            program: &[Instruction::EXILE],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5323), 1)],
        },
    ],
    ..CardRules::EMPTY
};
