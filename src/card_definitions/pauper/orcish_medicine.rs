pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::ChooseGrantKeywords {
                subject: Subject::Targets,
                choices: &[Keywords::LIFELINK, Keywords::INDESTRUCTIBLE],
            },
            Instruction::EnsureArmy {
                player: PlayerSet::Controller,
                token: Card::from_catalogue_id(15270),
            },
            Instruction::Amass {
                player: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
                subtype: &["Orc"],
                remember: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
