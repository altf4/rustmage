pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost {
            generic: 1,
            colored: [0, 0, 0, 0, 0, 1],
        }),
        one(TargetRule::OPPONENT),
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Targeted,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Remember,
            },
            Instruction::IfExiledLibraryCard {
                land: true,
                skip: 2,
            },
            Instruction::may_if(OptionalCondition::SourceInZone(TargetZone::Battlefield), 1),
            Instruction::ReturnSourceToHand(TargetZone::Battlefield),
        ],
    )],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
