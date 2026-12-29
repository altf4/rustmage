// Complete typed behavior from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::AddMana(ManaProduction::any_color(1))]),
        TriggeredAbility::untargeted(
            TriggerCondition::other_enters_you(EntryPredicate::CreaturePowerAtLeast(4)),
            &[Instruction::draw(1)],
        ),
    ],
    extras: &CardExtras {
        plot_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
