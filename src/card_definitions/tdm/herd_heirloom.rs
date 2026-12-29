// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(1),
            quality: &ManaQuality::restricted(ManaRestriction::CreatureSpells),
        })]),
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::PowerAtLeast(4),
            }),
            &[
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::TRAMPLE,
                },
                Instruction::GrantUntilEndTurn { ability: 0 },
            ],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::COMBAT_DAMAGE_TO_PLAYER),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
