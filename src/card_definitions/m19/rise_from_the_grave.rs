// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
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
