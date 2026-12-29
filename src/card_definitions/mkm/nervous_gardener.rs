pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTurnedFaceUp,
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::AllOf(&[
                SearchFilter::Land,
                SearchFilter::AnyOf(&[
                    SearchFilter::Subtype("Plains"),
                    SearchFilter::Subtype("Island"),
                    SearchFilter::Subtype("Swamp"),
                    SearchFilter::Subtype("Mountain"),
                    SearchFilter::Subtype("Forest"),
                ]),
            ]),
            1,
        ))],
    )],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec::fixed(ManaCost::with_symbols(
            0,
            &[ChoiceColor::Green],
        ))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
