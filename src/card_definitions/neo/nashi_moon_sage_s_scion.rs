pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility::ninjutsu(ManaCost::with_symbols(
        3,
        &[ChoiceColor::Black],
    ))],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Each,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Remember,
            },
            Instruction::GrantLimitedExilePlays {
                limit: 1,
                next_turn: false,
                life_instead_of_mana: true,
            },
        ],
    )],
    ..CardRules::EMPTY
};
