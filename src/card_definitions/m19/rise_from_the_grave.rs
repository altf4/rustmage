// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[Instruction::ReturnGraveyardTargetsWithCharacteristics(
            CharacteristicAddition {
                card_types: 0,
                creature_types: &["Zombie"],
                colors: 1 << ChoiceColor::Black.index(),
                duration: AnimationDuration::Permanent,
            },
        )],
    ),
    ..CardRules::EMPTY
};
