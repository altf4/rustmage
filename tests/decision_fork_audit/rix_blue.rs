use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    fixed_mana_plus_x(audit);
    token_redirection(audit);
    printed_link_choice(audit);
    destruction_power_through_devour(audit);
}

fn fixed_mana_plus_x(audit: &mut Audit) {
    const PAY: CardRules = spell(&[
        Instruction::MayPayManaPlusX {
            cost: ManaCost {
                colored: [1, 2, 0, 0, 0, 0],
                generic: 0,
            },
            skip: 1,
        },
        Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::ResolutionManaPaid),
    ]);
    let mut t = Deal::new(&["Opt"]).rules("Opt", &PAY).start(audit);
    t.resolve("Opt");
    assert_eq!(t.kind(), K::ResolutionX);
    t.act(Action::ChooseX { value: 3 });
    assert_eq!(t.kind(), K::ResolutionMana);
    t.pick(|action| matches!(action, Action::PayResolutionMana { .. }));
    assert_eq!(t.game().state.players[P0.index()].life, 23);
}

fn token_redirection(audit: &mut Audit) {
    const REDIRECT: CardRules = spell(&[Instruction::RedirectOpponentsTokenCreationThisTurn]);
    const CREATE: CardRules = spell(&[Instruction::CreateTokens {
        players: PlayerSet::Opponent,
        token: Card::from_catalogue_id(5296),
        amount: AmountValue::Fixed(1),
        tapped: false,
    }]);
    let mut t = Deal::new(&["Opt", "Shock", "Consider"])
        .rules("Opt", &REDIRECT)
        .rules("Shock", &REDIRECT)
        .rules("Consider", &CREATE)
        .start(audit);
    t.resolve("Opt");
    t.resolve("Shock");
    t.resolve("Consider");
    assert_eq!(t.game().actor(), Some(P1));
    let view = t.game().observe(P1).replacement_choice.unwrap();
    assert_eq!(view.token_redirections.len(), 2);
    t.act(Action::ChooseResolvedTokenReplacement {
        effect: view.token_redirections[1].id,
    });
    assert_eq!(t.game().controlled_token_ids(P0).count(), 1);
    assert_eq!(t.game().controlled_token_ids(P1).count(), 0);
}

fn printed_link_choice(audit: &mut Audit) {
    const TARGETS: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Creature));
    const fn ability(targets: TargetPlan, program: &'static [Instruction]) -> ActivatedAbility {
        ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            cost: ActivationCost::ZERO,
            targets,
            program,
            sorcery: false,
            once_per_turn: false,
        }
    }
    const SOURCE: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[
            ability(TARGETS, &[Instruction::ExileTargetsLinkedToAbility(0)]),
            ability(TARGETS, &[Instruction::ExileTargetsLinkedToAbility(1)]),
            ability(
                TargetPlan::NONE,
                &[Instruction::ChooseAbilityLinkedCreatureReturn(0)],
            ),
        ],
        ..CardRules::EMPTY
    };
    let name = "Ghost Vacuum";
    let bear = "Grizzly Bears";
    let angel = "Serra Angel";
    let mut t = Deal::new(&[name, bear, angel])
        .rules(name, &SOURCE)
        .start(audit);
    t.resolve(name);
    t.resolve(bear);
    t.resolve(angel);
    for (slot, target) in [(0, bear), (1, angel)] {
        t.announce_ability(name, slot);
        t.target_card(target);
        t.finish_payment();
        t.pass();
    }
    t.activate(name, 2);
    t.pass();
    assert_eq!(t.kind(), K::LinkedExile);
    let exact = t.game().object_ref(t.id(bear));
    let unrelated = t.game().object_ref(t.id(angel));
    t.reject(Action::ChooseLinkedExile { object: unrelated });
    t.act(Action::ChooseLinkedExile { object: exact });
    assert!(t.game().on_battlefield(exact.card));
    assert_eq!(t.game().object_view(unrelated.card).zone, Zone::Exile);
}

fn destruction_power_through_devour(audit: &mut Audit) {
    const GIVE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
            &[Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Opponent,
            }],
        ),
        ..CardRules::EMPTY
    };
    const WIPE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            })),
            &[
                Instruction::DestroyTargetPlayersCreaturesRememberPower(0),
                Instruction::DamagePlayerByRememberedCreaturePower,
            ],
        ),
        ..CardRules::EMPTY
    };
    let hellion = "Devouring Hellion";
    let survivor = "Zetalpa, Primal Dawn";
    let deputy = "Deputy of Detention";
    let mut t = Deal::new(&[hellion, survivor, deputy, "Shock", "Opt"])
        .rules("Shock", &GIVE)
        .rules("Opt", &WIPE)
        .start(audit);
    t.resolve(hellion);
    if t.kind() == K::EntryDevour {
        t.act(Action::FinishEntryDevour);
    }
    t.resolve(survivor);
    t.cast("Shock", Some(t.target(hellion)));
    t.pass();

    t.resolve(deputy);
    t.target_card(hellion);
    if t.game().legal_actions().contains(&Action::FinishTargets) {
        t.act(Action::FinishTargets);
    }
    t.pass();
    assert_eq!(t.game().object_view(t.id(hellion)).zone, Zone::Exile);

    t.cast("Opt", Some(Target::Player(P0)));
    t.pass();
    assert_eq!(t.kind(), K::EntryDevour);
    assert_eq!(t.game().state.players[P0.index()].life, 20);
    let exact = t.game().object_ref(t.id(survivor));
    t.act(Action::ChooseEntryDevour { object: exact });
    if t.kind() == K::EntryDevour {
        t.act(Action::FinishEntryDevour);
    }
    assert_eq!(t.game().object_view(exact.card).zone, Zone::Graveyard);
    assert!(t.game().on_battlefield(t.id(hellion)));
    assert_eq!(t.game().state.players[P0.index()].life, 15);
}
