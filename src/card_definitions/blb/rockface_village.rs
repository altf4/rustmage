const OWN_PERMANENT: TargetRule = TargetRule::your_permanent(0);

const fn subtype(predicate: &'static TargetPredicate) -> TargetRule {
    TargetRule::Filtered {
        base: &OWN_PERMANENT,
        predicate,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::colored(ChoiceColor::Red, 1),
            quality: &ManaQuality::restricted(ManaRestriction::CreatureSpells),
        })]),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana_and_tap(ManaCost::RED),
                one(TargetRule::Union(&[
                    subtype(&TargetPredicate::Subtype("Lizard")),
                    subtype(&TargetPredicate::Subtype("Mouse")),
                    subtype(&TargetPredicate::Subtype("Otter")),
                    subtype(&TargetPredicate::Subtype("Raccoon")),
                ])),
                &[
                    Instruction::grow(Subject::Targets, 1, 0),
                    Instruction::GrantKeywords {
                        subject: Subject::Targets,
                        keywords: Keywords::HASTE,
                    },
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
