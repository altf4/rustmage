const INGEST: Instruction = Instruction::ExileTopLibrary {
    players: PlayerSet::DamagedPlayer,
    amount: AmountValue::Fixed(1),
    result: LibraryExile::Only,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[INGEST],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            3,
            &[ChoiceColor::Blue, ChoiceColor::Black],
        )),
        &[
            Instruction::draw(1),
            Instruction::ExileTopLibrary {
                players: PlayerSet::Opponent,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Only,
            },
        ],
    )],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
