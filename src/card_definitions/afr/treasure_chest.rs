pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(4))
        },
        &[
            Instruction::RollDice(DiceRollSpec::D20),
            Instruction::IfDieResult {
                minimum: 1,
                maximum: 1,
                skip: 1,
            },
            Instruction::lose_life(3),
            Instruction::IfDieResult {
                minimum: 2,
                maximum: 9,
                skip: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(5302), 5),
            Instruction::IfDieResult {
                minimum: 10,
                maximum: 19,
                skip: 2,
            },
            Instruction::gain_life(3),
            Instruction::draw(3),
            Instruction::IfDieResult {
                minimum: 20,
                maximum: 20,
                skip: 1,
            },
            Instruction::search_required(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 1,
                destination: SearchDestination::HandOrBattlefieldIfArtifact,
                tapped: false,
                reveal: false,
            }),
        ],
    )],
    ..CardRules::EMPTY
};
