pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::draw(2), Instruction::discard(2)]),
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                guard: StepGuard::ClassLevelAtLeast(3),
                event: &TriggerCondition::SpellCast {
                    relation: CastRelation::You,
                    filter: CastFilter::InstantSorcery,
                    ordinal: None,
                },
            },
            &[Instruction::DamageByObject {
                actor: DamageActor::Event(AmountValue::Stat(
                    StatValue::InstantSorcerySpellsCastThisTurn,
                )),
                players: Some(PlayerSet::Opponent),
            }],
        ),
    ],
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(1),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(
                    0,
                    &[ChoiceColor::Blue, ChoiceColor::Red],
                )),
                &[Instruction::GainClassLevel(2)],
            )
        },
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(
                    3,
                    &[ChoiceColor::Blue, ChoiceColor::Red],
                )),
                &[Instruction::GainClassLevel(3)],
            )
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::TapMana {
            recipients: ManaRecipients::Controlled(CREATURE_KIND),
            condition: Some(StatValue::SourceClassLevelAtLeast(2)),
            production: ManaProduction::Tagged {
                production: &ManaProduction::Choice {
                    mask: colors::BLUE | colors::RED,
                    amount: 1,
                },
                quality: &ManaQuality::restricted(ManaRestriction::InstantSorceryOrClassLevel),
            },
        }],
    }],
    ..CardRules::EMPTY
};
