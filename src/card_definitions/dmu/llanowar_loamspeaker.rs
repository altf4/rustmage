const TAP: ActivatedAbility = ActivatedAbility::tap(&[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            ..TAP
        },
        ActivatedAbility {
            targets: one(TargetRule::your_permanent(LAND_KIND)),
            program: &[Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                    base: Some((3, 3)),
                    keywords: Keywords::HASTE,
                    duration: AnimationDuration::EndOfTurn,
                },
            )],
            sorcery: true,
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
