pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(4, &[ChoiceColor::Red; 2]),
            megamorph: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::dies(&[Instruction::ReturnDepartedPermanentFaceDownUnderYourControl]),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfTurnedFaceUp,
            &[Instruction::damage_players(PlayerSet::Each, 2)],
        ),
    ],
    ..CardRules::EMPTY
};
