pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::graveyard(0, TargetRelation::Opponent)),
        program: &[Instruction::PutTargetsInLibrary(LibraryPosition::Bottom)],
    }],
    activated: &[ActivatedAbility::cycling_with(
        ManaCost::with_symbols(1, &[ChoiceColor::White]),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::BasicLand,
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
