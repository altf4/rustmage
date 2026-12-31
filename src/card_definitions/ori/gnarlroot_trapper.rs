// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                life: 1,
                ..ActivationCost::ZERO
            },
            &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::colored(ChoiceColor::Green, 1),
                quality: &ManaQuality::restricted(ManaRestriction::CreatureSpellSubtype("Elf")),
            })],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::YOUR_CREATURE,
                    predicate: &TargetPredicate::Subtype("Elf"),
                },
                predicate: &TargetPredicate::Attacking,
            }),
            &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::DEATHTOUCH,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
