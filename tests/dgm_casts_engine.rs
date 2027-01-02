//! Alternative programs, named spell costs and origin guards, using public
//! casting decisions with scoped rules on existing printed identities.
use crate::{
    forks::{aim, branch},
    passes, pay_if_pending,
    support::*,
    target_card,
};
use rustmage::CardName;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const RED: Mana = [0, 0, 0, 1, 0, 0];
const OVERLOAD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::YOUR_CREATURE)),
        &[
            Instruction::grow(Subject::Targets, 1, 0),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FIRST_STRIKE,
            },
        ],
    ),
    extras: &CardExtras {
        overload: Some(&OverloadSpec {
            mana: ManaCost::with_symbols(1, &[ChoiceColor::Red]),
            program: &[
                Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 1, 0),
                Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::FIRST_STRIKE),
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const PROTECTED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::PROTECTION_RED.union(Keywords::HEXPROOF),
    ..CardRules::EMPTY
};
const TAX: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentNoncreatureSpellTax(1)],
    }],
    ..CardRules::EMPTY
};
const NAME: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NoncreatureNonlandCardName),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::OpponentCannotCastChosenName,
            StaticAbilityFragment::NamedSpellReduction(2),
        ],
    }],
    ..CardRules::EMPTY
};
const SPLIT: Card = Card::from_catalogue_id(16539); // Fire // Ice
const FUSE: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::draw(2)]),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(16540),
            Card::from_catalogue_id(16541),
        ]),
        fuse: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const WATCHER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CastFromOwnLibrary(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        }),
        &[Instruction::COPY_SPELL],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::RevealLibraryTop,
            StaticAbilityFragment::CastFromLibraryTop(CastFilter::InstantSorcery),
        ],
    }],
    ..CardRules::EMPTY
};

fn overload(card: CardId) -> Action {
    Action::AnnounceOverload {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    }
}
fn split(card: CardId, half: SplitHalf) -> Action {
    Action::AnnounceSplit {
        card,
        half,
        method: CastMethod::Normal,
        flash_surcharge: false,
    }
}
fn name(name: &str) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(CardName::from_name(name).unwrap()),
    }
}
fn naming_source(g: &mut Game) -> CardId {
    let id = put(g, P, "Hill Giant", Zone::Hand);
    cast(g, id, None);
    passes(g);
    id
}

#[test]
fn overload_is_optional_untargeted_and_fixes_recipients_only_as_it_resolves() {
    let _rules =
        fixture_rules::activate(&[(Card::Shock, &OVERLOAD), (Card::GrizzlyBears, &PROTECTED)]);
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Shock", Zone::Hand);
    let normal = Action::AnnounceCast { card: spell };
    let all = overload(spell);
    let wire = serde_json::to_string(&all).unwrap();
    assert_eq!(serde_json::from_str::<Action>(&wire).unwrap(), all);
    reject(&mut g, normal.clone());
    g.state.players[0].mana = RED;
    reject(&mut g, all.clone());
    let paid = [0, 0, 0, 1, 0, 1];
    g.state.players[0].mana = paid;
    assert!(g.legal_actions().contains(&all)); // Legal even with an empty battlefield.
    let protected = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let opposing = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    reject(&mut g, normal.clone());
    let own = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let mut single = g.clone();
    branch(&mut single, normal);
    reject(&mut single, target_card(protected));
    reject(&mut single, target_card(opposing));
    aim(&mut single, Target::Card(own));
    act(&mut single, Action::PayCosts { payment: RED });
    settle(&mut single);
    assert_eq!(stats(&single, own), (4, 3));
    assert_eq!(stats(&single, protected), (2, 2));
    branch(&mut g, all);
    reject(&mut g, target_card(own));
    reject(&mut g, Action::PayCosts { payment: RED });
    branch(&mut g, Action::PayCosts { payment: paid });
    let item = &g.state.stack[0];
    assert_eq!(item.cast.unwrap().method, CastMethod::Overload);
    assert_eq!(item.mana_value(), 1);
    assert!(item.targets.is_empty());
    assert_eq!(g.observe(Q).spell_characteristics[0].mana_value, 1);
    let response = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    settle(&mut g);
    for id in [own, response] {
        assert_eq!(stats(&g, id), (4, 3));
        assert!(g.keywords(id).contains(Keywords::FIRST_STRIKE));
    }
    assert_eq!(stats(&g, opposing), (3, 3));
    assert_eq!(stats(&g, protected), (3, 2));
    assert!(g.keywords(protected).contains(Keywords::FIRST_STRIKE));
    let late = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    assert_eq!(stats(&g, late), (3, 3));
    g.finish_cleanup();
    assert_eq!(stats(&g, protected), (2, 2));
    assert!(!g.keywords(protected).contains(Keywords::FIRST_STRIKE));
}

#[test]
fn own_library_trigger_copies_the_paid_method_even_with_an_independent_permission() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &OVERLOAD), (Card::HillGiant, &WATCHER)]);
    let mut g = scenario(P);
    let watcher = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let hand = put(&mut g, P, "Shock", Zone::Hand);
    let next = put(&mut g, P, "Divination", Zone::Library);
    let top = put(&mut g, P, "Shock", Zone::Library);
    let known = |game: &Game, viewer| {
        game.observe(viewer).known_library_top[0].map(|view| (view.object, view.card))
    };
    // The opponent sees the revealed face without the private slot identity.
    assert_eq!(
        known(&g, Q),
        Some((RevealedLibraryCard::FACE_ONLY, Card::Shock))
    );
    assert_eq!(known(&g, P), Some((g.object_ref(top), Card::Shock)));
    let mut hand_cast = g.clone();
    act(&mut hand_cast, overload(hand));
    pay(&mut hand_cast);
    assert_eq!(hand_cast.state.stack.len(), 1);
    let mut targeted = g.clone();
    let bear = put(&mut targeted, P, "Grizzly Bears", Zone::Battlefield);
    cast(&mut targeted, top, Some(Target::Card(watcher)));
    assert_eq!(targeted.state.stack.len(), 2);
    passes(&mut targeted);
    let copy = targeted.retarget_view().unwrap().item;
    assert!(copy.is_copy);
    assert_eq!(copy.targets[0].target, Target::Card(watcher));
    branch(
        &mut targeted,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(bear),
        },
    );
    branch(&mut targeted, Action::FinishStackTargets);
    settle(&mut targeted);
    assert_eq!(stats(&targeted, bear), (3, 2));
    assert_eq!(stats(&targeted, watcher), (4, 3));

    branch(&mut g, overload(top));
    assert_eq!(known(&g, Q), None);
    assert_eq!(known(&g, P), None);
    assert!(!g.observe(Q).objects.iter().any(|o| o.id == next));
    pay(&mut g);
    assert_eq!(
        known(&g, Q),
        Some((RevealedLibraryCard::FACE_ONLY, Card::Divination))
    );
    assert_eq!(known(&g, P), Some((g.object_ref(next), Card::Divination)));
    assert_eq!(g.state.stack.len(), 2);
    assert_eq!(g.state.stack[0].cast.unwrap().origin, Zone::Library);
    let mut countered = g.clone();
    let cancel = put(&mut countered, Q, "Cancel", Zone::Hand);
    if countered.actor() != Some(Q) {
        act(&mut countered, Action::Pass);
    }
    cast(&mut countered, cancel, Some(Target::Spell(top)));
    settle(&mut countered);
    assert_eq!(countered.object_view(top).zone, Zone::Graveyard);
    assert_eq!(stats(&countered, watcher), (4, 3));
    passes(&mut g);
    assert!(g.retarget_view().is_none());
    let copy = &g.state.stack[1];
    assert!(copy.is_copy && copy.targets.is_empty());
    assert_eq!(copy.cast.unwrap().method, CastMethod::Overload);
    assert_eq!(copy.cast.unwrap().payment, [0; 6]);
    assert_eq!(copy.mana_value(), 1);
    settle(&mut g);
    assert_eq!(stats(&g, watcher), (5, 3));
    assert_eq!(g.state.players[0].instant_sorcery_cast_this_turn, 1);

    // The guard depends on cast origin even when an unrelated permission pays the cost.
    let provider = put(&mut g, P, "One with the Multiverse", Zone::Battlefield);
    let permission = g.object_ref(provider);
    act(
        &mut g,
        Action::AnnounceFreeFromPermission {
            card: next,
            face: CastFace::Normal,
            permission,
            flash_surcharge: false,
        },
    );
    pay_if_pending(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 4);
}

#[test]
fn chosen_half_reduces_fuse_and_bans_only_spells_with_that_name_for_the_opponent() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &NAME), (SPLIT, &FUSE)]);
    let mut root = scenario(P);
    let source = naming_source(&mut root);
    for viewer in [P, Q] {
        let entry = root.observe(viewer).entry_value.unwrap();
        assert_eq!(entry.kind, EntryChoiceKind::NoncreatureNonlandCardName);
        assert!(entry.opponent_hand.is_none());
    }
    reject(&mut root, name("Forest"));
    reject(&mut root, name("Grizzly Bears"));
    assert!(CardName::from_name("Fire // Ice").is_none());
    let choices = root.legal_actions();
    for legal in ["Fire", "Ice", "Time Walk", "Black Lotus"] {
        assert!(choices.contains(&name(legal)));
    }
    for (chosen, banned, allowed) in [
        ("Fire", SplitHalf::Left, SplitHalf::Right),
        ("Ice", SplitHalf::Right, SplitHalf::Left),
    ] {
        let mut g = root.clone();
        branch(&mut g, name(chosen));
        let own = spawn(&mut g, P, SPLIT, Zone::Hand);
        let rival = spawn(&mut g, Q, SPLIT, Zone::Hand);
        let both = split(own, SplitHalf::Both);
        let paid = [0, 1, 0, 1, 0, 0];
        g.state.players[0].mana = paid;
        assert!(g.legal_actions().contains(&split(own, banned)));
        let mut departed = g.clone();
        departed.move_object(source, Zone::Exile);
        reject(&mut departed, both.clone());
        let mut stolen = g.clone();
        stolen.change_controller(stolen.object_ref(source), Q);
        stolen.state.players[0].mana = [8; 6];
        reject(&mut stolen, both.clone());
        stolen.state.priority = Q;
        stolen.state.players[1].mana = paid;
        branch(&mut stolen, split(rival, SplitHalf::Both));
        pay(&mut stolen);
        assert_eq!(stolen.state.stack[0].cast.unwrap().payment, paid);
        let mut opposing = g.clone();
        act(&mut opposing, Action::Pass);
        reject(&mut opposing, split(rival, banned));
        reject(&mut opposing, split(rival, SplitHalf::Both));
        assert!(opposing.legal_actions().contains(&split(rival, allowed)));
        branch(&mut g, both);
        branch(&mut g, Action::PayCosts { payment: paid });
        assert_eq!(g.state.stack[0].mana_value(), 4);
        settle(&mut g);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
    }
}

fn named_provider(g: &mut Game, chosen: &str) -> CardId {
    let provider = put(g, P, "Hill Giant", Zone::Battlefield);
    g.set_entry_value(
        g.object_ref(provider),
        EntryChoiceValue::CardName(CardName::from_name(chosen).unwrap()),
    );
    provider
}

#[test]
fn named_reduction_applies_to_the_total_after_taxes_and_never_pays_colored_symbols() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &NAME),
        (Card::Shock, &OVERLOAD),
        (Card::GrizzlyBears, &TAX),
    ]);
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Shock", Zone::Hand);
    let first = named_provider(&mut g, "Shock");
    let tax = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 3];
    reject(&mut g, overload(spell));
    g.state.players[0].mana = RED;
    let mut one = g.clone();
    branch(&mut one, overload(spell));
    branch(&mut one, Action::PayCosts { payment: RED });
    settle(&mut one);
    assert_eq!(stats(&one, first), (4, 3));
    assert_eq!(stats(&one, tax), (2, 2));
    put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    reject(&mut g, overload(spell));
    let second = named_provider(&mut g, "Shock");
    branch(&mut g, overload(spell));
    branch(&mut g, Action::PayCosts { payment: RED });
    settle(&mut g);
    assert_eq!(stats(&g, second), (4, 3));
}

#[test]
fn choosing_x_and_kicker_uses_the_discount_on_the_whole_spell_once() {
    const X_DRAW: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::ChosenX,
            )],
        ),
        extras: &CardExtras {
            x_symbols: 1,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    const KICK: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::KickerCount,
            )],
        ),
        extras: &CardExtras {
            independent_kicker_costs: Some([
                ManaCost {
                    generic: 2,
                    ..ManaCost::ZERO
                },
                ManaCost::GREEN,
            ]),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let draw = Card::from_name("Finale of Revelation").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &NAME),
        (draw, &X_DRAW),
        (Card::Shock, &KICK),
    ]);
    let mut g = scenario(P);
    named_provider(&mut g, draw.name());
    let card = spawn(&mut g, P, draw, Zone::Hand);
    let paid = [0, 2, 0, 0, 0, 1];
    g.state.players[0].mana = paid;
    act(&mut g, Action::AnnounceCast { card });
    reject(&mut g, Action::ChooseX { value: 4 });
    branch(&mut g, Action::ChooseX { value: 3 });
    branch(&mut g, Action::PayCosts { payment: paid });
    assert_eq!(g.state.stack[0].mana_value(), 5);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 3);
    named_provider(&mut g, "Shock");
    let card = put(&mut g, P, "Shock", Zone::Hand);
    g.state.players[0].mana = RED;
    act(&mut g, Action::AnnounceCast { card });
    reject(&mut g, Action::ChooseKickerCosts { slots: 3 });
    branch(&mut g, Action::ChooseKickerCosts { slots: 1 });
    branch(&mut g, Action::PayCosts { payment: RED });
    assert_eq!(g.state.stack[0].cast.unwrap().kicker_slots, Some(1));
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 21);
}

#[test]
fn named_cost_index_is_shared_by_all_proposals_in_a_visit() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &NAME)]);
    for n in [8, 48, 96] {
        let mut g = scenario(P);
        for _ in 0..n {
            named_provider(&mut g, "Divination");
        }
        let spells: Vec<_> = (0..n)
            .map(|_| put(&mut g, P, "Divination", Zone::Hand))
            .collect();
        g.state.players[0].mana = [0, 1, 0, 0, 0, 0];
        Game::take_static_spell_tax_rows();
        let menu = g.legal_actions();
        let rows = Game::take_static_spell_tax_rows();
        assert!(spells.iter().all(|&id| menu.iter().any(|a| matches!(a,
            Action::Cast {card,..} | Action::AnnounceCast {card} if *card == id))));
        assert!(
            (2 * n..=24 * n + 64).contains(&rows),
            "{n} providers and spells required {rows} rows"
        );
    }
}

const EXILE_TOP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ExileTopCastFree {
            amount: AmountValue::Fixed(1),
            kinds: 12,
        }],
    ),
    ..CardRules::EMPTY
};
const CARD_COPY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileRandomGraveyardRemember(1),
            Instruction::CopyRememberedExileCastFree { excluded_kinds: 3 },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn an_exiled_card_and_an_exiled_card_copy_each_offer_only_single_halves() {
    for (rules, origin) in [(&EXILE_TOP, Zone::Library), (&CARD_COPY, Zone::Graveyard)] {
        let _rules = fixture_rules::activate(&[(Card::Divination, rules), (SPLIT, &FUSE)]);
        let mut g = scenario(P);
        let card = spawn(&mut g, P, SPLIT, origin);
        let target = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let offer = put(&mut g, P, "Divination", Zone::Hand);
        cast(&mut g, offer, None);
        g.state.players[0].mana = [0; 6];
        passes(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Exile);
        let object = g.observe(P).resolution_free_casts.unwrap().remaining[0];
        assert_eq!(object == g.object_ref(card), origin == Zone::Library);
        let free = |face| Action::CastExiledDuringResolution { object, face };
        reject(&mut g, free(CastFace::Fused));
        reject(&mut g, free(CastFace::Normal));
        assert!(g.legal_actions().contains(&free(CastFace::SplitLeft)));
        branch(&mut g, free(CastFace::SplitRight));
        aim(&mut g, Target::Card(target));
        pay_if_pending(&mut g);
        if matches!(g.state.pending, Pending::ResolutionCasts { .. }) {
            branch(&mut g, Action::FinishResolutionCasts);
        }
        let receipt = g.state.stack[0].cast.unwrap();
        assert_eq!(
            (
                receipt.origin,
                receipt.method,
                receipt.face,
                receipt.payment
            ),
            (Zone::Exile, CastMethod::Free, CastFace::SplitRight, [0; 6])
        );
        settle(&mut g);
        assert!(g.object_view(target).tapped);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
        assert_eq!(
            g.object_view(card).zone,
            if origin == Zone::Library {
                Zone::Graveyard
            } else {
                Zone::Exile
            }
        );
    }
}

#[test]
fn free_offer_cannot_switch_to_overload_even_with_mana_available() {
    let _rules =
        fixture_rules::activate(&[(Card::Divination, &EXILE_TOP), (Card::Shock, &OVERLOAD)]);
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Shock", Zone::Library);
    let a = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let offer = put(&mut g, P, "Divination", Zone::Hand);
    cast(&mut g, offer, None);
    passes(&mut g);
    reject(&mut g, overload(spell));
    reject(
        &mut g,
        Action::AnnounceOverload {
            card: spell,
            face: CastFace::Normal,
            flash_surcharge: false,
            origin: PaidCastOrigin::PaidResolution,
        },
    );
    let object = g.object_ref(spell);
    branch(
        &mut g,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    aim(&mut g, Target::Card(a));
    pay_if_pending(&mut g);
    if matches!(g.state.pending, Pending::ResolutionCasts { .. }) {
        branch(&mut g, Action::FinishResolutionCasts);
    }
    assert_eq!(g.state.stack[0].cast.unwrap().method, CastMethod::Free);
    settle(&mut g);
    assert_eq!(stats(&g, a), (3, 2));
    assert_eq!(stats(&g, b), (3, 3));
}

#[test]
fn overloading_with_a_limited_top_permission_spends_it_only_on_commit() {
    const LIMITED: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::LookAtLibraryTop,
                StaticAbilityFragment::CastInstantSorceryFromLibraryTopOnceEachTurn,
            ],
        }],
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &LIMITED), (Card::Shock, &OVERLOAD)]);
    let mut g = scenario(P);
    let provider = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let next = put(&mut g, P, "Shock", Zone::Library);
    let card = put(&mut g, P, "Shock", Zone::Library);
    let overloads = |g: &Game| {
        g.legal_actions()
            .into_iter()
            .filter(|a| {
                matches!(
                    a,
                    Action::AnnounceLibraryTop {
                        method: CastMethod::Overload,
                        ..
                    }
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(overloads(&g).len(), 1);
    reject(&mut g, overload(card));
    let action = overloads(&g).pop().unwrap();
    branch(&mut g, action);
    assert!(g.observe(P).used_library_top_cast_permissions.is_empty());
    reject(&mut g, Action::PayCosts { payment: RED });
    assert!(g.observe(P).used_library_top_cast_permissions.is_empty());
    pay(&mut g);
    assert_eq!(g.observe(P).used_library_top_cast_permissions.len(), 1);
    assert_eq!(g.state.stack[0].cast.unwrap().method, CastMethod::Overload);
    settle(&mut g);
    assert_eq!(stats(&g, provider), (3, 2));
    assert_eq!(
        g.observe(P).known_library_top[0].unwrap().object,
        g.object_ref(next)
    );
    assert!(g.observe(Q).known_library_top[0].is_none());
    assert!(overloads(&g).is_empty());
}
