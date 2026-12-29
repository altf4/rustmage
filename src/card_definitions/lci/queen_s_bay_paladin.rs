// The entry counter and target's graveyard mana value survive the zone change.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(0),
                predicate: &TargetPredicate::Subtype("Vampire"),
            },
        ),
        program: &[
            Instruction::return_targets(
                ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::Finality, 1),
            ),
            Instruction::LoseLifeTargetCardManaValue(PlayerSet::Controller),
        ],
    }],
    ..CardRules::EMPTY
};
