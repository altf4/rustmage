const DINOSAUR: Card = Card::from_catalogue_id(5570);
const TREASURE: Card = Card::from_catalogue_id(5302);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING.union(Keywords::FIRST_STRIKE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(2),
                result: LibraryExile::Remember,
            },
            Instruction::GrantExiled(ExileGrant::play(ExileWindow::ThisTurn)),
            Instruction::IfExiledLibraryCard {
                land: true,
                skip: 1,
            },
            Instruction::create_tokens(DINOSAUR, 1),
            Instruction::IfExiledLibraryCard {
                land: false,
                skip: 1,
            },
            Instruction::create_tokens(TREASURE, 1),
        ],
    )],
    ..CardRules::EMPTY
};
