// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_CHOSEN_COLOR,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(3)).with_self_sacrifice(),
            one(TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(0),
                predicate: &TargetPredicate::HasAdventure,
            }),
            &[Instruction::RETURN_TO_HAND],
        ),
    ],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::Color),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
