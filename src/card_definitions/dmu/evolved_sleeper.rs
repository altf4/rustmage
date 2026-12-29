pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black])),
            &[
                Instruction::SetCreatureTypes {
                    subject: Subject::Source,
                    types: &["Human", "Cleric"],
                },
                Instruction::SetBaseStatsPermanent {
                    subject: Subject::Source,
                    power: Some(2),
                    toughness: Some(2),
                },
            ],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
            &[
                Instruction::IfSourceCreatureSubtype {
                    subtype: "Cleric",
                    skip: 3,
                },
                Instruction::put_counters(Subject::Source, CounterKind::Deathtouch, 1),
                Instruction::SetCreatureTypes {
                    subject: Subject::Source,
                    types: &["Phyrexian", "Human", "Cleric"],
                },
                Instruction::SetBaseStatsPermanent {
                    subject: Subject::Source,
                    power: Some(3),
                    toughness: Some(3),
                },
            ],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black; 2])),
            &[
                Instruction::IfSourceCreatureSubtype {
                    subtype: "Phyrexian",
                    skip: 3,
                },
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
                Instruction::draw(1),
                Instruction::lose_life(1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
