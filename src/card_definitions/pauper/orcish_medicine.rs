pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::ChooseGrantKeywords {
                subject: Subject::Targets,
                choices: &[Keywords::LIFELINK, Keywords::INDESTRUCTIBLE],
            },
            Instruction::ensure_army(Card::from_catalogue_id(15270)),
            Instruction::amass(&["Orc"], 1),
        ],
    ),
    ..CardRules::EMPTY
};
