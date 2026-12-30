pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::up_to(
            2,
            TargetRule::in_your_graveyard(CREATURE_KIND),
        )),
        &[
            Instruction::ReturnGraveyardTargetsWithCharacteristics(CharacteristicAddition {
                card_types: 0,
                creature_types: &["Zombie"],
                colors: colors::BLACK,
                duration: AnimationDuration::Permanent,
            }),
            Instruction::PutSourceInLibrary {
                origin: crate::engine::Zone::Stack,
                position: LibraryPosition::Bottom,
            },
        ],
    ),
    ..CardRules::EMPTY
};
