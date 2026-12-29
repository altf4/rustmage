// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::OpponentControlsMoreLands, 1),
            event: &TriggerCondition::YOUR_UPKEEP,
        },
        &[Instruction::create_tokens(Card(5302), 1)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White])),
        one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(0),
            predicate: &TargetPredicate::Subtype("Treasure"),
        }),
        &[
            Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Opponent,
            },
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
