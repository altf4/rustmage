const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::attachment_stats(1, 0),
        StaticAbilityFragment::AttachmentKeywords(Keywords::TRAMPLE),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::RollDice(DiceRollSpec::D20),
        Instruction::IfDieResult {
            minimum: 1,
            maximum: 9,
            skip: 1,
        },
        Instruction::create_tokens(Card::from_catalogue_id(5324), 1),
        Instruction::IfDieResult {
            minimum: 10,
            maximum: 20,
            skip: 1,
        },
        Instruction::JobSelect {
            token: Card::from_catalogue_id(5324),
        },
    ])],
    activated: &[ActivatedAbility::equip(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Red],
    ))],
    static_groups: GROUPS,

    ..CardRules::EMPTY
};
