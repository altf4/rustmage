pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter::YOURS.with_subtype("Ox"),
            Keywords::DOUBLE_STRIKE,
        ))],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrAttacks,
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Remember,
            },
            Instruction::IfExiledLibraryCard {
                land: true,
                skip: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(5479), 1),
            Instruction::IfExiledLibraryCard {
                land: false,
                skip: 1,
            },
            Instruction::GrantExiled(ExileGrant::cast(ExileWindow::ThroughNextTurn)),
        ],
    )],
    ..CardRules::EMPTY
};
