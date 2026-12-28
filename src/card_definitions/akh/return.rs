// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 0,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::ExileGraveTargets,
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5258),
                amount: 1,
                tapped: false,
            },
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17643)),
        aftermath: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
