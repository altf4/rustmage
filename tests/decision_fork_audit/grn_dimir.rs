use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const PROVIDER: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OptionalAdditionalSurveilCards(2)],
        }],
        ..opener(2, 2)
    };
    const LOOK: CardRules = spell(&[Instruction::Surveil(1)]);

    for accepts in [[false, false], [true, false], [true, true]] {
        let mut t = Deal::new(&["Opt", "Grizzly Bears", "Bear Cub"])
            .rules("Opt", &LOOK)
            .rules("Grizzly Bears", &PROVIDER)
            .rules("Bear Cub", &PROVIDER)
            .top(&["Forest", "Island", "Mountain", "Plains", "Swamp"])
            .start(audit);
        let providers = ["Grizzly Bears", "Bear Cub"].map(|name| {
            let provider = t.game().object_view(t.id(name));
            assert_eq!(provider.zone, Zone::Battlefield);
            provider.reference
        });
        t.resolve("Opt");
        let mut amount = 1;
        let mut seen_sources = BTreeSet::new();
        for accept in accepts {
            assert_eq!(t.kind(), K::SurveilIncrease);
            let acting_view = t.game().observe(P0);
            let opposing_view = t.game().observe(P1);
            assert!(acting_view.library_choice.is_none());
            assert!(opposing_view.library_choice.is_none());
            assert!(!acting_view.players[P0.index()].surveilled_this_turn);
            let offer = acting_view.surveil_increase.unwrap();
            assert_eq!(Some(offer), opposing_view.surveil_increase);
            assert!(seen_sources.insert(offer.source));
            assert_eq!(offer.current_look, amount);
            assert_eq!(offer.additional_cards, 2);
            t.act(Action::ChooseOptional { accept });
            amount += if accept { 2 } else { 0 };
        }
        assert_eq!(seen_sources, BTreeSet::from(providers));

        assert_eq!(t.kind(), K::EffectLibrary);
        let looked = t.game().observe(P0).library_choice.unwrap();
        assert_eq!(looked.remaining.len(), amount);
        assert!(t.game().observe(P1).library_choice.is_none());
        let buried = looked.remaining[0].id;
        t.act(Action::ArrangeLibrary {
            card: buried,
            destination: LibraryDestination::Graveyard,
        });
        for card in looked.remaining.iter().skip(1) {
            t.act(Action::ArrangeLibrary {
                card: card.id,
                destination: LibraryDestination::Top,
            });
        }
        assert_eq!(t.game().object_view(buried).zone, Zone::Graveyard);
        assert!(t.game().observe(P1).players[P0.index()].surveilled_this_turn);
    }
    graveyard_cast_selection(audit);
    combat_library_selection(audit);
    choose_x_for_a_virtual_spell(audit);
}

fn graveyard_cast_selection(audit: &mut Audit) {
    const LOOK: CardRules = spell(&[
        Instruction::Surveil(1),
        Instruction::ChooseInstantSorceryGraveyardCastThisTurn,
    ]);
    let mut t = Deal::new(&["Opt"])
        .rules("Opt", &LOOK)
        .top(&["Shock", "Island"])
        .start(audit);
    t.resolve("Opt");
    let observation = t.game().observe(P0);
    let buried = observation.library_choice.unwrap().remaining[0].id;
    t.act(Action::ArrangeLibrary {
        card: buried,
        destination: LibraryDestination::Graveyard,
    });
    assert_eq!(t.kind(), K::EffectChoice);
    let object = t.game().object_ref(buried);
    t.act(Action::ChooseEffectObject { object });
    let observation = t.game().observe(P0);
    let [permission] = observation.paid_graveyard_cast_permissions.as_slice() else {
        panic!("expected one exact permission");
    };
    assert_eq!(permission.exact_card, Some(object));
    t.act(Action::AnnounceGraveyardPaid {
        object,
        permission: permission.id,
        face: CastFace::Normal,
        method: CastMethod::Normal,
        flash_surcharge: false,
    });
    t.act(Action::ChooseTarget {
        target: Target::Player(P1),
    });
    t.pay();
    t.pass();
    assert_eq!(t.game().object_view(buried).zone, Zone::Exile);
}

fn combat_library_selection(audit: &mut Audit) {
    const THIEF: CardRules = CardRules {
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SourceCombatDamageToPlayer,
            targets: TargetPlan::NONE,
            program: &[Instruction::SelectPlayerLibraryFaceDownCast {
                player: PlayerSet::DamagedPlayer,
                look: 3,
            }],
        }],
        ..opener(2, 2)
    };
    let mut t = Deal::new(&["Grizzly Bears"])
        .rules("Grizzly Bears", &THIEF)
        .start(audit);
    t.until(K::Attackers);
    let attacker = t.id("Grizzly Bears");
    t.act(Action::Attack { card: attacker });
    t.act(Action::FinishAttackers);
    t.until(K::EffectLibrarySelection);
    let private = t.game().observe(P0).library_selection.unwrap();
    assert_eq!(private.remaining.len(), 3);
    assert!(t.game().observe(P1).library_selection.is_none());
    let card = private.remaining[1].id;
    t.act(Action::SelectLibrary { card });
    t.act(Action::FinishLibrarySelection);
    let hidden_ref = t.game().object_ref(card);
    assert!(t.game().exiled_face_down(hidden_ref));
    assert!(
        t.game()
            .observe(P0)
            .objects
            .iter()
            .any(|object| object.reference == hidden_ref)
    );
    assert!(
        t.game()
            .observe(P1)
            .objects
            .iter()
            .all(|object| object.reference != hidden_ref)
    );
    assert!(
        !t.game()
            .legal_actions()
            .contains(&Action::PlayLand { card })
    );
}

fn choose_x_for_a_virtual_spell(audit: &mut Audit) {
    const COPY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
            &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: false,
                exceptions: CopyExceptions::NONE,
            }],
        ),
        ..CardRules::EMPTY
    };
    const MAGE: CardRules = CardRules {
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 0, 1, 0, 0],
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::ManaValueExactly {
                base: &TargetRule::YourSpellKinds { kinds: 4 | 8 },
                amount: AmountValue::ChosenX,
                value: None,
            })),
            ..ability(&[
                Instruction::ActivationX,
                Instruction::CopyTargetSpell {
                    group: 0,
                    retarget: false,
                    exceptions: CopyExceptions::NONE,
                },
            ])
        }],
        ..opener(2, 2)
    };
    let mut t = Deal::new(&["Divination", "Opt", "Shock", "Grizzly Bears"])
        .rules("Opt", &COPY)
        .rules("Grizzly Bears", &MAGE)
        .start(audit);
    t.cast("Divination", None);
    t.cast("Opt", Some(Target::Spell(t.id("Divination"))));
    t.pass();
    let stack_spell = t.game().state.stack.last().unwrap();
    assert!(stack_spell.is_copy);
    let exact = Target::Stack(stack_spell.id);
    t.cast("Shock", Some(Target::Player(P1)));
    t.announce_ability("Grizzly Bears", 0);
    assert_eq!(t.kind(), K::X);
    t.reject(Action::ChooseX { value: 2 });
    t.act(Action::ChooseX { value: 3 });
    t.reject(Action::ChooseTarget {
        target: Target::Spell(t.id("Shock")),
    });
    t.act(Action::ChooseTarget { target: exact });
    t.pay();
    t.pass();
    let second_copy = t.game().state.stack.last().unwrap();
    assert!(second_copy.is_copy);
    assert_eq!(second_copy.mana_value(), 3);
}
