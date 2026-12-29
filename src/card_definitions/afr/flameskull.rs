pub(in crate::cards) const RULES: CardRules = CardRules {
    keywords: Keywords::FLYING.union(Keywords::CANT_BLOCK),
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::ExileGraveyardArrival {
            from: TriggerObject::Source,
            result: ArrivalExile::RememberOrSkip(2),
        },
        Instruction::ExileTopLibrary {
            players: PlayerSet::Controller,
            amount: AmountValue::Fixed(1),
            result: LibraryExile::Append,
        },
        Instruction::GrantLimitedExilePlays {
            limit: 1,
            next_turn: true,
            life_instead_of_mana: false,
        },
    ])],
    ..CardRules::EMPTY
};
