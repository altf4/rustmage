use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    exact_land_return_payment(audit);
    timed_grant_after_cleanup_funds_a_real_spell(audit);
}

fn exact_land_return_payment(audit: &mut Audit) {
    const RETURNER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            cost: ActivationCost {
                generic: 1,
                colored: [0, 0, 0, 0, 1, 0],
                mana_component: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ReturnLands(2),
                    filter: SacrificeFilter {
                        kinds: 2,
                        other: false,
                        keywords: Keywords::NONE,
                        source_only: false,
                        nonland: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                }),
                ..ActivationCost::ZERO
            },
            ..ability(&[Instruction::ReturnSourceToHand(TargetZone::Graveyard)])
        }],
        ..CardRules::EMPTY
    };
    let mut trial = Deal::new(&["Hill Giant", "Island", "Shock"])
        .rules("Hill Giant", &RETURNER)
        .start(audit);
    let forest = trial.id("Forest");
    trial.act(Action::PlayLand { card: forest });
    let island = trial.id("Island");
    let source = trial.id("Hill Giant");
    trial.resolve("Hill Giant");
    trial.cast("Shock", Some(Target::Card(source)));
    trial.pass();
    assert_eq!(trial.game().object_view(source).zone, Zone::Graveyard);
    trial.main_phase(3);
    trial.act(Action::PlayLand { card: island });
    trial.announce_ability("Hill Giant", 0);
    assert_eq!(trial.kind(), K::AdditionalCost);
    let choice = |land| Action::ChooseAdditionalCost {
        object: trial.game().object_ref(land),
    };
    let first = choice(forest);
    let second = choice(island);
    trial.act(first.clone());
    assert_eq!(trial.kind(), K::AdditionalCost);
    assert_eq!(trial.game().object_view(forest).zone, Zone::Battlefield);
    trial.reject(first);
    trial.act(second);
    trial.act(Action::TapMana { card: forest });
    trial.act(Action::TapMana { card: island });
    trial.pay();
    assert_eq!(trial.game().object_view(forest).zone, Zone::Hand);
    assert_eq!(trial.game().object_view(island).zone, Zone::Hand);
    assert_eq!(trial.game().object_view(source).zone, Zone::Graveyard);
    trial.pass();
    assert_eq!(trial.game().object_view(source).zone, Zone::Hand);
}

fn timed_grant_after_cleanup_funds_a_real_spell(audit: &mut Audit) {
    const GRANT: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantControlledCreatureActivationUntilNextTurn(
                0,
            )],
        }],
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            ..ability(&[Instruction::AddMana(ManaProduction::any_color(1))])
        }],
        extras: &CardExtras {
            self_granted_activation_templates: &[0],
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let mut trial = Deal::new(&[
        "Fervent Champion",
        "Grizzly Bears",
        "The World Spell",
        "Unsummon",
    ])
    .rules("The World Spell", &GRANT)
    .start(audit);
    let recipient = trial.id("Fervent Champion");
    let other_creature = trial.id("Grizzly Bears");
    let spell = trial.id("Unsummon");
    trial.resolve("Fervent Champion");
    trial.resolve("Grizzly Bears");
    trial.resolve("The World Spell");
    trial.pass();
    trial.main_phase(2);
    assert_eq!(trial.game().actor(), Some(P1));
    let source = trial.game().object_ref(recipient);
    let rows = trial.game().observe(P1).self_granted_abilities.unwrap();
    let row = rows.iter().find(|row| row.recipient == source).unwrap();
    assert_eq!(row.expires_at_next_turn_of, Some(P0));
    let choice = |grant_timestamp| Action::AnnounceSelfGrantedMana {
        source,
        grant_timestamp,
        counter_payment: Counters::default(),
        production: [0, 1, 0, 0, 0, 0],
    };
    trial.act(Action::Pass);
    trial.announce("Unsummon");
    trial.act(Action::ChooseTarget {
        target: Target::Card(other_creature),
    });
    if trial
        .game()
        .legal_actions()
        .contains(&Action::FinishTargets)
    {
        trial.act(Action::FinishTargets);
    }
    assert_eq!(trial.kind(), K::PayCosts);
    trial.reject(choice(row.timestamp + 1));
    trial.act(choice(row.timestamp));
    trial.pay();
    trial.pay();
    assert_eq!(trial.game().object_view(spell).zone, Zone::Stack);
    assert!(trial.game().object_view(recipient).tapped);
    trial.pass();
    trial.main_phase(3);
    assert!(trial.game().observe(P0).self_granted_abilities.is_none());
    trial.reject(choice(row.timestamp));
}
