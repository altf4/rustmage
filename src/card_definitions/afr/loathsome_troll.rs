pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green])),
            &[
                Instruction::RollDice(DiceRollSpec::D20),
                Instruction::IfDieResult {
                    minimum: 1,
                    maximum: 9,
                    skip: 1,
                },
                Instruction::PutSourceInLibrary {
                    origin: crate::engine::Zone::Graveyard,
                    position: LibraryPosition::TOP,
                },
                Instruction::IfDieResult {
                    minimum: 10,
                    maximum: 19,
                    skip: 1,
                },
                Instruction::ReturnSourceToHand(TargetZone::Graveyard),
                Instruction::IfDieResult {
                    minimum: 20,
                    maximum: 20,
                    skip: 1,
                },
                Instruction::ReturnSource(ReturnSpec::OWNER.tapped()),
            ],
        )
    }],

    ..CardRules::EMPTY
};
