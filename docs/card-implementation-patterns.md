# Reusing card rules across sets

Look for another card that makes the same decisions, changes the same objects
and lasts for the same duration. Compare the complete Oracle and pinned XMage
implementations, including the other faces. A reminder, a modal label or one
matching sentence can hide a different cost, choice or trigger.

Keep the definition and its provenance together in
[`src/card_definitions/<set>/`](../src/card_definitions). Each set compiles
independently. Use the shared [card types](../crates/engine/src/cards.rs) for
reusable values and [`CardRules`](../crates/engine/src/card_definitions/mod.rs)
for the printed abilities. Put state-dependent behavior in the engine. Use
`..CardRules::EMPTY` and `..CardExtras::EMPTY` for omitted fields.

## Find examples

Start with a phrase that describes the rule. From the repository root,
this example finds the Rust paths for cards with a power threshold of eight,
including cards that lack the formidable ability word.

```sh
python3 - <<'PY'
import json
from pathlib import Path
from scripts.oracle_facts import load

facts, _ = load(".")
cards = json.loads(Path("data/catalogue-identities.json").read_text())["cards"]
for card in cards:
    if card["category"] != "physical":
        continue
    rules = facts.get(card["oracle_id"], {})
    for face in rules.get("card_faces") or [rules]:
        if "total power 8 or greater" in face.get("oracle_text", "").lower():
            print(card["name"], Path("src/card_definitions") / card["path"])
            break
PY
```

Some supplemental entries pin a hash instead of storing the Oracle body.
Search the corresponding Rust values and XMage dependencies too, then
look for scenarios that exercise both sides of the threshold.

```sh
rg -l -F 'FormidableCondition.java' src/card_definitions -g '*.json'
rg -l -F 'ControlledTotalCreaturePower' src/card_definitions -g '*.rs'
rg -n 'formidable|total_power' tests
```

An XMage dependency is a lead. Check what actually uses it on each face,
then read the Rust definition and its scenarios. Copy only the behavior
that applies to the new card. Keep the new card's own source records.

## Read beyond the matching sentence

- [Arashin Sunshield](../src/card_definitions/tdm/arashin_sunshield.rs) and
  [Gravegouger](../src/card_definitions/pauper/gravegouger.rs) have the same
  entry text. Both target up to two cards in a single graveyard. Use
  `Instruction::EXILE` for Sunshield and `Instruction::EXILE_LINKED` for
  Gravegouger. Its [leave trigger](../tests/pauper_scenarios/triggered9.rs)
  must return only the cards exiled by that instance.
- [Apostle of Purifying Light](../src/card_definitions/m20/apostle_of_purifying_light.rs)
  and [Intrepid Paleontologist](../src/card_definitions/lci/intrepid_paleontologist.rs)
  pay the same cost to exile a graveyard card. Only the Paleontologist
  needs to keep a link for [casting Dinosaur spells](../tests/lci_cards_d_m_graveyards.rs).
- [Psychic Corrosion](../src/card_definitions/m19/psychic_corrosion.rs)
  and [Aether Syphon](../src/card_definitions/dft/aether_syphon.rs) share a
  draw trigger and mill effect. Syphon wraps `CardDrawn` in
  `TriggerCondition::When` to check max speed. Test a draw
  [below and at max speed](../tests/dft_white_blue_cards_speed.rs).

## Where the differences belong

### Mana, costs and payments

| Examples | Shared behavior | What the card supplies |
| --- | --- | --- |
| [Blood Crypt](../src/card_definitions/ecl/blood_crypt.rs) and [Elegant Parlor](../src/card_definitions/mkm/elegant_parlor.rs) | Basic land types supply the mana abilities | Only the entry payment, tapped status and surveil trigger need authored rules. A type-changing effect can replace those mana abilities. |
| [Pillar of Origins](../src/card_definitions/xln/pillar_of_origins.rs) and [Unclaimed Territory](../src/card_definitions/xln/unclaimed_territory.rs) | Use `TAP_ANY_COLOR_FOR_CHOSEN_CREATURE_SPELL` with the same as-entry choice. | Territory also taps for colorless. [Eclipsed Realms](../src/card_definitions/ecl/eclipsed_realms.rs) offers a smaller list and permits Kindred spells. [Cavern of Souls](../src/card_definitions/lci/cavern_of_souls.rs) can make the spell uncounterable. |
| [New Horizons](../src/card_definitions/fdn/new_horizons.rs) and [Grafted Growth](../src/card_definitions/neo/grafted_growth.rs) | An attached land can tap for two mana of any one color | The entry triggers differ. Only Grafted Growth may target a noncreature Vehicle. |
| [Starfleet Academy](../src/card_definitions/trk/starfleet_academy.rs) and [Three Tree City](../src/card_definitions/blb/three_tree_city.rs) | `ManaProduction::ChoiceStat` produces a chosen color immediately | The Academy counts distinct creature types among non-Borg creatures you control. The City counts creatures you control of the type chosen as it entered. |
| [Drannith Healer](../src/card_definitions/iko/drannith_healer.rs) and [Boon of the Wish-Giver](../src/card_definitions/iko/boon_of_the_wish_giver.rs) | `ActivatedAbility::cycling(generic(1))` | Drannith Healer also has a separate trigger for cycling another card. |
| [Bloodfeather Phoenix](../src/card_definitions/mom/bloodfeather_phoenix.rs) and [Smothering Tithe](../src/card_definitions/rna/smothering_tithe.rs) | `Instruction::MayPayCosts` | Use `may_pay` for the controller. Tithe names the drawing player. Payment returns the Phoenix, while refusal creates the Treasure. |
| [Krumar Initiate](../src/card_definitions/tdm/krumar_initiate.rs), [Vicious Rivalry](../src/card_definitions/sos/vicious_rivalry.rs) and [Fix What’s Broken](../src/card_definitions/sos/fix_what_s_broken.rs) | Declare X once and pay X life in addition to all other costs. | Krumar Initiate also charges X in mana, one black mana and a tap. The spells have fixed mana costs. [Festival of Embers](../src/card_definitions/blb/festival_of_embers.rs) adds a separate payment of one life when casting from the graveyard, even at X = 1. With [Songcrafter Mage](../src/card_definitions/tdm/songcrafter_mage.rs), X is chosen before the creature that reduces the generic mana cost. |
| [Syncopate](../src/card_definitions/fin/syncopate.rs) and [No More Lies](../src/card_definitions/mkm/no_more_lies.rs) | `CounterUnlessPay` with exile on a successful counter | Use `ResolutionCost::generic` with `AmountValue::ChosenX` or `AmountValue::Fixed(3)`. List alternative costs separately and keep the parts of each payment together. |
| [Spectral Denial](../src/card_definitions/tdm/spectral_denial.rs) and [Temur Battlecrier](../src/card_definitions/tdm/temur_battlecrier.rs) | Count creatures you control with power 4 or greater | Spectral Denial discounts itself. Battlecrier discounts spells during your turn. [Dragonhawk, Fate's Tempest](../src/card_definitions/blb/dragonhawk_fate_s_tempest.rs) uses that count on resolution. |
| [Valgavoth, Terror Eater](../src/card_definitions/dsk/valgavoth_terror_eater.rs) and [Emrakul, the Exigent Doom](../src/card_definitions/fra/emrakul_the_exigent_doom.rs) | A ward cost sacrifices three permanents together | Valgavoth excludes lands. Emrakul accepts them. |
| [Consumed by Greed](../src/card_definitions/blb/consumed_by_greed.rs) and [Extract a Confession](../src/card_definitions/mkm/extract_a_confession.rs) | `SacrificeGreatestPower` lets the affected player break ties. | Consumed targets its opponent. If a promised gift leaves only the graveyard target legal, the opponent still draws and keeps their creatures. Extract with evidence affects every opponent without targeting. |
| [Starseer Mentor](../src/card_definitions/blb/starseer_mentor.rs) and [Torment of Venom](../src/card_definitions/hou/torment_of_venom.rs) | `SacrificeDiscardOrLoseLife` offers a nonland permanent, a discard or a life loss. | The Mentor targets the player. Torment asks the targeted creature's controller and excludes that exact creature from the sacrifice. |
| [Spare Dagger](../src/card_definitions/afr/spare_dagger.rs) and [Sunfire Torch](../src/card_definitions/lci/sunfire_torch.rs) | A granted attack trigger offers a sacrifice. A separate reflexive trigger chooses a target. | The equipment names the exact object to sacrifice. The attacker deals one or two damage. |

### Damage, life and counters

| Examples | Shared behavior | What the card supplies |
| --- | --- | --- |
| [Soul's Fire](../src/card_definitions/pauper/soul_s_fire.rs) and [Bite Down](../src/card_definitions/fdn/bite_down.rs) | `Instruction::power_damage(&[0], 1)` | The second target can be any legal damage recipient for Soul's Fire. Bite Down requires an opposing creature or planeswalker. Group zero supplies the damage source. |
| [Goblin Chainwhirler](../src/card_definitions/dom/goblin_chainwhirler.rs) and [End the Festivities](../src/card_definitions/vow/end_the_festivities.rs) | One damage event for the whole group | The trigger or spell supplies the timing. Preserve the order in which the program visits players and permanents. |
| [Stromkirk Noble](../src/card_definitions/fdn/stromkirk_noble.rs) and [Bloodcrazed Neonate](../src/card_definitions/pauper/bloodcrazed_neonate.rs) | `TriggerCondition::COMBAT_DAMAGE_TO_PLAYER` | Bind the damage dealer once. A trigger on equipment uses `ATTACHED_COMBAT_DAMAGE_TO_PLAYER` for its bearer. Keep the Neonate’s attack requirement separate. |
| [Tormentor's Helm](../src/card_definitions/khm/tormentor_s_helm.rs) and [Simian Sling](../src/card_definitions/neo/simian_sling.rs) | The equipped creature deals the damage. `DamageByObject` identifies the dealer separately from the ability's source. | Check the defending player and whether the creature had lifelink when it left the battlefield. [Pain for All](../src/card_definitions/eoe/pain_for_all.rs) also uses the creature as the dealer, with an amount based on its power or the damage it received. |
| [Yamabushi's Storm](../src/card_definitions/pauper/yamabushi_s_storm.rs) and [Crush the Weak](../src/card_definitions/khm/crush_the_weak.rs) | Both give damaged creatures an exile replacement for the turn. Put `DamageExile::Creatures` on the hit that creates the replacement. | [Underworld Fires](../src/card_definitions/thb/underworld_fires.rs) uses `DamageExile::Permanents` for all damaged permanents. Redirect damage to a planeswalker with [Gideon's Sacrifice](../src/card_definitions/war/gideon_s_sacrifice.rs) to test the difference. |
| [Pox Plague](../src/card_definitions/sos/pox_plague.rs) and [Fraying Omnipotence](../src/card_definitions/m19/fraying_omnipotence.rs) | `LoseLifeFraction` followed by two `ChooseHalf` instructions | Pox rounds down and counts all permanents. Fraying rounds up and counts creatures. Resolve the life loss, discards and sacrifices in that order. |
| [The Endstone](../src/card_definitions/eoe/the_endstone.rs) and [Torgaar, Famine Incarnate](../src/card_definitions/dom/torgaar_famine_incarnate.rs) | `SetPlayersLife` with a fraction of starting life | The Endstone rounds up for its controller. Torgaar rounds down for up to one target player. Both preserve life gain and loss rules. |
| [Call In a Professional](../src/card_definitions/snc/call_in_a_professional.rs) and [Roiling Vortex](../src/card_definitions/znr/roiling_vortex.rs) | `ProhibitLifeGainThisTurn` sets a restriction on each affected player. | Call In a Professional bars everyone. The Vortex activation bars only opponents. |
| [Shimmercreep](../src/card_definitions/ecl/shimmercreep.rs) and [Gray Merchant of Asphodel](../src/card_definitions/thb/gray_merchant_of_asphodel.rs) | `DrainLife` samples an amount once | Shimmercreep gains the same X it calculated. The Merchant gains the life actually lost. Test with Bloodletter of Aclazotz, which can double the loss. |
| [Star Pupil](../src/card_definitions/stx/star_pupil.rs) and [The Ozolith](../src/card_definitions/iko/the_ozolith.rs) | `PutSavedCounters` copies the complete multiset of counters. | Read Star Pupil's own counters or the departing creature's counters for The Ozolith. Preserve the target restriction on Star Pupil. |
| [Vraska, Swarm's Eminence](../src/card_definitions/war/vraska_swarm_s_eminence.rs) and [Zagras, Thief of Heartbeats](../src/card_definitions/znr/zagras_thief_of_heartbeats.rs) | Resolve the exact `Subject` named by the effect. | One hit can identify two objects. Vraska puts the counter on `DamageDealer` when it has deathtouch. Zagras destroys the planeswalker identified by `DamageRecipient` and requires combat damage. |
| [Surrak and Goreclaw](../src/card_definitions/mom/surrak_and_goreclaw.rs) and [Quilled Greatwurm](../src/card_definitions/fdn/quilled_greatwurm.rs) | Place counters on the original creature with `PutCounters`. | The entrant gets one counter. The combat dealer gets as many counters as damage dealt. Check that a change of controller preserves the recipient and leaving play invalidates it. |
| [Oath of Ajani](../src/card_definitions/aer/oath_of_ajani.rs) and [Brokers Ascendancy](../src/card_definitions/snc/brokers_ascendancy.rs) | Put counters on creatures you control | Use `put_group_counters` for one group. Brokers Ascendancy needs a single event with two clauses so an animated planeswalker receives both counter kinds together. |

### Continuous effects, combat and tap choices

| Examples | Shared behavior | What the card supplies |
| --- | --- | --- |
| [Aqueous Form](../src/card_definitions/pauper/aqueous_form.rs) and [Vorrac Battlehorns](../src/card_definitions/pauper/vorrac_battlehorns.rs) | `StaticAbilityFragment::AttachmentRule` | A blocking restriction persists through loss of the creature's abilities. A granted keyword such as trample is subject to ability removal. |
| [Fear of Death](../src/card_definitions/vow/fear_of_death.rs) and [Spontaneous Mutation](../src/card_definitions/pauper/spontaneous_mutation.rs) | `ScalingModifier` on the enchanted creature | Both read the Aura controller's graveyard. [Disturbing Conversion](../src/card_definitions/mom/disturbing_conversion.rs) reads the creature controller's graveyard. |
| [Frilled Sea Serpent](../src/card_definitions/m20/frilled_sea_serpent.rs) and [Artful Dodge](../src/card_definitions/pauper/artful_dodge.rs) | `Instruction::cannot_be_blocked` | The activation affects its source. The spell affects its target. Both impose a rule on that incarnation until cleanup. |
| [Jace, Arcane Strategist](../src/card_definitions/war/jace_arcane_strategist.rs) and [Tezzeret’s Gatebreaker](../src/card_definitions/m19/tezzeret_s_gatebreaker.rs) | `ControlledCreaturesCannotBeBlockedThisTurn` | This rule applies to creatures you control when blocking matters, including ones that arrived after resolution. A restriction on an individual target stays with that exact object. |
| [Maja, Bretagard Protector](../src/card_definitions/khm/maja_bretagard_protector.rs) and [Benalish Marshal](../src/card_definitions/dom/benalish_marshal.rs) | `CreatureGroupBonus` with `CreatureFilter::OTHER_YOURS` | The bonus applies once to each matching creature. [Samut, the Driving Force](../src/card_definitions/dft/samut_the_driving_force.rs) uses the same recipients and scales power by the controller’s current speed. |
| [Trollbred Guardian](../src/card_definitions/rna/trollbred_guardian.rs) and [Dominion Supervisor](../src/card_definitions/trk/dominion_supervisor.rs) | `CounterKeywords` grants trample in layer six | The Guardian requires a +1/+1 counter. The Supervisor accepts any counter. A later effect can remove either grant. |
| [Bearer of Glory](../src/card_definitions/tdm/bearer_of_glory.rs) and [Duelist of Deep Faith](../src/card_definitions/one/duelist_of_deep_faith.rs) | A keyword grant to the source during your turn | Use the same recipient and timing for first strike. Keep each creature’s other abilities in their own groups. |
| [Rocketeer Boostbuggy](../src/card_definitions/dft/rocketeer_boostbuggy.rs) and [Giant Beaver](../src/card_definitions/otj/giant_beaver.rs) | Use the same power check for crew and saddle, including when [Marvin, Murderous Mimic](../src/card_definitions/dsk/marvin_murderous_mimic.rs) gains the ability. | Exclude the activating creature. Saddle 3 also requires sorcery timing. [Interface Ace](../src/card_definitions/dft/interface_ace.rs) uses toughness only when the permanent being crewed is a Vehicle or the one being saddled is a Mount. Check Marvin’s own types. |
| [Honeymoon Hearse](../src/card_definitions/vow/honeymoon_hearse.rs) and [Mobilizer Mech](../src/card_definitions/neo/mobilizer_mech.rs) | Use `AnimationSpec::artifact(AnimationDuration::EndOfTurn)` with the Vehicle's own printed size. | Tap two creatures to animate the Hearse itself. The Mech’s crew trigger animates up to one other target Vehicle you control. |
| [Serpentine Ambush](../src/card_definitions/vow/serpentine_ambush.rs) and [Startling Development](../src/card_definitions/iko/startling_development.rs) | `ChangeForm` preserves card types and sets color, creature type and base stats together | A 5/5 or 4/4 blue Serpent keeps its abilities, counters and other card types. Startling Development also has cycling. |
| [Twitch](../src/card_definitions/pauper/twitch.rs) and [Rejoinder](../src/card_definitions/sos/prepare_elite_interceptor_rejoinder.rs) | One optional tap or untap, then a draw | Rejoinder targets a creature. Twitch can also target a land or artifact. Declining the change still draws a card. |

### Deaths, zone changes and copies

| Examples | Shared behavior | What the card supplies |
| --- | --- | --- |
| [Odric’s Outrider](../src/card_definitions/mid/odric_s_outrider.rs) and [Excalbian Gamemaster](../src/card_definitions/trk/excalbian_gamemaster.rs) | `DepartureRule::SELF_OR_YOUR_CREATURE_DIES` covers one printed ability. | “This creature” refers to the source even after it loses the creature type. Other objects must still be creatures you control. |
| [Boggart Cursecrafter](../src/card_definitions/ecl/boggart_cursecrafter.rs) and [Boggart Mischief](../src/card_definitions/ecl/boggart_mischief.rs) | Use `TriggeredAbility::on_departure` with the Goblin subtype. | Cursecrafter sees another Goblin such as an unanimated Firdoch Core. Mischief requires a Goblin creature. |
| [Elephant Guide](../src/card_definitions/pauper/elephant_guide.rs) and [Sylvok Lifestaff](../src/card_definitions/pauper/sylvok_lifestaff.rs) | Both check the exact permanent the source was attached to just before it went to the graveyard. | Use `ENCHANTED_PERMANENT_DIES` for the Aura and `EQUIPPED_CREATURE_DIES` for the Equipment. If [Casualties of War](../tests/war_cards_multicolor_remainder.rs) destroys Wind Zendikon and then the land, the Aura still refers to that land. The Equipment requires a creature. |
| [Dross Scorpion](../src/card_definitions/pauper/dross_scorpion.rs) and [Morbid Opportunist](../src/card_definitions/mid/morbid_opportunist.rs) | `DepartureRule` examines the battlefield immediately before the event | The Scorpion sees itself by identity and other artifact creatures individually. The Opportunist sees one or more other creatures and triggers only once per turn. |
| [Murderous Rider](../src/card_definitions/eld/murderous_rider.rs) and [The Cauldron of Eternity](../src/card_definitions/eld/the_cauldron_of_eternity.rs) | `PutDeathOnLibraryBottom` | Choose the source’s own death or the independent event. If both trigger, the second one cannot move the same card again, even if the card has returned to the graveyard. |
| [Mortus Strider](../src/card_definitions/pauper/mortus_strider.rs) and [Immortal Phoenix](../src/card_definitions/m20/immortal_phoenix.rs) | `ReturnEventCardToHand` | Follow the death event to its exact resulting card. Moving that card again can break the link. |
| [Elderfang Ritualist](../src/card_definitions/khm/elderfang_ritualist.rs) and [Morcant's Loyalist](../src/card_definitions/ecl/morcant_s_loyalist.rs) | Target another Elf card in your graveyard | Both exclude the card that just died. The Loyalist's battlefield bonus is an independent ability. |
| [Cling to Dust](../src/card_definitions/thb/cling_to_dust.rs) and [Ignis Scientia](../src/card_definitions/fin/ignis_scientia.rs) | `MoveTargets` records the result in one pass | Use `exile_checking_type` for “if it was” and `exile_counted` for “exiled this way”. A replacement can prevent the move without making the target illegal. |
| [Bard Class](../src/card_definitions/afr/bard_class.rs) and [Chandra, Fire Artisan](../src/card_definitions/war/chandra_fire_artisan.rs) | `exile_and_play_this_turn(n)` grants paid plays of the exact cards. | The class requires level three and a legendary cast. Chandra uses loyalty. [Oracle's Vault](../src/card_definitions/akh/oracle_s_vault.rs) grants free plays only for its second ability. |
| [Jace Reawakened](../src/card_definitions/otj/jace_reawakened.rs) and [Codie, Ravenous Codex](../src/card_definitions/fra/codie_ravenous_codex.rs) | `Instruction::COPY_SPELL` retains the original spell's last details even after a counterspell. | Keep the restriction on the trigger. Jace watches all spells you cast for the rest of the turn. Codie watches only prepared spells you cast. |
| [Impostor Syndrome](../src/card_definitions/spm/impostor_syndrome.rs) and [The Notary Hobbits](../src/card_definitions/hob/the_notary_hobbits.rs) | `Instruction::copy_tokens_with` removes legendary as a copiable exception | One copies the damage dealer. The other makes two copies of itself only when it enters as a nontoken. [Adagia, Windswept Bastion](../src/card_definitions/eoe/adagia_windswept_bastion.rs) uses the same instruction to add legendary. |

### Drawing, discarding and library order

| Examples | Shared behavior | What the card supplies |
| --- | --- | --- |
| [Genesis Wave](../src/card_definitions/fdn/genesis_wave.rs) and [Ajani, Outland Chaperone](../src/card_definitions/ecl/ajani_outland_chaperone.rs) | Both use `SelectLibrary` with a mana value limit. | `Permanent` includes Battles and lands. `NonlandPermanent` excludes every land, including artifact lands. Preserve the public reveal or private look. |
| [Dark Confidant](../src/card_definitions/fin/dark_confidant.rs) and [Caustic Bronco](../src/card_definitions/otj/caustic_bronco.rs) | `RevealTopToHandLoseManaValue` | Both take the controller’s revealed card without drawing. A saddled Bronco charges opponents the life. |
| [Fissure Wizard](../src/card_definitions/znr/fissure_wizard.rs) and [Bitter Reunion](../src/card_definitions/bro/bitter_reunion.rs) | `may_discard_to_draw` makes a fixed draw contingent on paying the full discard. | Draw one or two respectively. `discard_up_to_draw` is for a variable number drawn according to how many cards the player discarded. |
| [Alpharael, Dreaming Acolyte](../src/card_definitions/eoe/alpharael_dreaming_acolyte.rs) and [Thirst for Knowledge](../src/card_definitions/msh/thirst_for_knowledge.rs) | Use `DiscardOneMatchingOr` with the artifact filter. The controller can choose to discard any two cards instead. | Draw two or three first. [Winternight Stories](../src/card_definitions/tdm/winternight_stories.rs) accepts a creature instead, even when cast via harmonize. |
| [Dangerous Wager](../src/card_definitions/pauper/dangerous_wager.rs) and [Tolarian Winds](../src/card_definitions/pauper/tolarian_winds.rs) | Both discard the whole hand simultaneously, preserving each player's private order. | Wager draws two cards. Winds and the second mode of [Borrowed Knowledge](../src/card_definitions/sos/borrowed_knowledge.rs) read the number actually discarded. [Queen Kayla bin-Kroog](../src/card_definitions/bro/queen_kayla_bin_kroog.rs) also needs the exact discarded cards. [Awaken the Erstwhile](../src/card_definitions/rna/awaken_the_erstwhile.rs) needs one count per player. |
| [Raphael’s Technique](../src/card_definitions/tmt/raphael_s_technique.rs) and [Step Between Worlds](../src/card_definitions/otj/step_between_worlds.rs) | `OptionalWheel` collects the public decisions first. | Raphael’s Technique lets the players who accepted order their discards privately. Step Between Worlds shuffles each participant’s hand and graveyard into their library. |
| [Skullcap Snail](../src/card_definitions/lci/skullcap_snail.rs) and [Yarok's Fenlurker](../src/card_definitions/m20/yarok_s_fenlurker.rs) | Both use `Instruction::exile_from_hand` for the opponent's private choice. | Only Snail requires a legal target. [Nicol Bolas, God-Pharaoh](../src/card_definitions/hou/nicol_bolas_god_pharaoh.rs) asks for two cards and moves both together. |
| [Daggerfang Duo](../src/card_definitions/blb/daggerfang_duo.rs) and [Stitcher’s Supplier](../src/card_definitions/m19/stitcher_s_supplier.rs) | Mill the stated number of cards | The Duo’s optional mill needs the full amount available. The Supplier’s mandatory mill moves as many as possible. |
| [Feldon's Cane](../src/card_definitions/fdn/feldon_s_cane.rs) and [Clear the Mind](../src/card_definitions/rna/clear_the_mind.rs) | Shuffle the graveyard into the library as one event | The Cane shuffles the controller's graveyard. Clear the Mind targets a player and draws a card afterward. |
| [Excommunicate](../src/card_definitions/pauper/excommunicate.rs) and [Totally Lost](../src/card_definitions/war/totally_lost.rs) | `PutTargetsInLibrary(LibraryPosition::TOP)` | Both use the owner’s library even if the controller changed. Keep the target restriction on the spell. [Bury in Books](../src/card_definitions/stx/bury_in_books.rs) uses `FromTop(2)`. |

## Match the declaration to the words

For loyalty abilities use `ActivatedAbility::loyalty`. Preserve loyalty
changes of zero and extra activation conditions. The last ability on
[Jace, Reality Sculptor](../src/card_definitions/fra/jace_reality_sculptor.rs)
counts loyalty on Jaces you control when you activate it.
Use `ActivatedAbility::STATION` for the station cost and counters.
`ActivatedAbility::FOOD` is the printed or granted ability to gain three
life. Having the Food subtype alone does not grant it.

For keyword abilities, look for a named `TriggeredAbility` first. For instance,
[Topiary Lecturer](../src/card_definitions/sos/topiary_lecturer.rs) uses
`INCREMENT`, which compares mana spent to each stat on cast and on resolution.
`MENTOR` supplies the required target and power checks. `EVOKE_SACRIFICE`
and `OFFSPRING_COPY` cover the trigger. Their casting costs still belong on
the card. [Mulldrifter](../src/card_definitions/pauper/mulldrifter.rs)
uses `CardExtras::evoke` to register the same price for the alternative
cost and the sacrifice check. [Wistfulness](../src/card_definitions/ecl/wistfulness.rs)
uses `CardExtras::evoke_with_cast_alternatives` because it also has two
regular hybrid payment options beyond the base cost. Only the last three
options are evoke costs.

Use `CardExtras::TRANSFORMING` on the front of a transforming card. If
there are other fields, use `..CardExtras::TRANSFORMING`. Both
[Nicol Bolas, the Ravager](../src/card_definitions/m19/nicol_bolas_the_ravager_nicol_bolas_the_arisen.rs)
and [Clive, Ifrit's Dominant](../src/card_definitions/fin/clive_ifrit_s_dominant_ifrit_warden_of_inferno.rs)
exile themselves and return transformed. The permanent keeps the front's
mana value under [rule 202.3b](https://media.wizards.com/2026/downloads/MagicCompRules%2020260619.pdf#page=49).
A modal card like [Jennifer Walters](../src/card_definitions/msh/jennifer_walters_the_sensational_she_hulk.rs)
allows a choice of faces and leaves this flag off. The catalogue build
checks the distinction against the pinned layout.

For an entry prompt with restricted mana, a client can call
[`entry.deck_mana_types(main.iter().copied())`](../crates/engine/src/engine_entry_choices.rs)
on the acting player's observation. It uses printed creature types from
the supplied deck, including modal spell faces. A changeling does not
suggest every type. Preserve the [full set of legal choices](../tests/xln_artifacts_cards.rs)
even if the query returns no matches. This client helper scans the source's
mana instructions once, each supplied card and eligible face once, then
the offered types in prompt order. It reads no game zones.

For a single printed symbol, use a cost such as `ManaCost::BLUE`. For
multiple symbols use `ManaCost::with_symbols`. [Mentor of the Meek](../src/card_definitions/hoc/mentor_of_the_meek.rs)
offers a single generic payment during resolution with
`Instruction::may_pay_generic::<1>(1)`. The type argument specifies the
amount. The argument in parentheses counts the instructions skipped on
refusal. Keep this payment separate from the cost of activating an ability.

Use `.with_self_sacrifice()` when a source sacrifices itself as part of
its activation cost. [Flight Spellbomb](../src/card_definitions/pauper/flight_spellbomb.rs)
taps and sacrifices itself. [Horizon Spellbomb](../src/card_definitions/pauper/horizon_spellbomb.rs)
also costs two mana to activate. Both offer an optional single colored
payment to draw when they go to the graveyard from the battlefield, even
when they were destroyed. If a cost asks its controller to choose a
permanent to sacrifice, use an additional cost with the printed filter.

For a tap cost with a mana payment, use `ActivationCost::mana_and_tap`.
Check how the ability produces mana. Starfleet Academy and Three Tree City
use `Instruction::AddMana` with a `ManaProduction` the payment planner can
evaluate. [Radiant Lotus](../src/card_definitions/dft/radiant_lotus.rs)
targets a player, so it uses the stack. Its controller chooses the color
as it resolves. [Quintorius Kand](../src/card_definitions/lci/quintorius_kand.rs)
has a loyalty ability that adds mana based on the number of cards actually
exiled. These two effects use `AddManaScaled` with the facts recorded
on their stack items.

The same combat can give several triggers different sets of attackers.
[Boosted Sloop](../src/card_definitions/dft/boosted_sloop.rs) uses
`TriggerCondition::YouAttack` once for the player. With two attacking Birds
that have flying and a Bear with a counter, the following abilities also
trigger once each.

| Observer | Declared attackers it counts |
| --- | --- |
| [Choco, Seeker of Paradise](../src/card_definitions/fin/choco_seeker_of_paradise.rs) | Both Birds, even if one leaves before the trigger resolves |
| [Teo, Spirited Glider](../src/card_definitions/tla/teo_spirited_glider.rs) | The two creatures with flying |
| [Metropolis Angel](../src/card_definitions/snc/metropolis_angel.rs) | The Bear with a counter |

Use `TriggerCondition::attack_with` for a minimum number of qualifying
attackers in a single declaration. Attacking two defenders still produces
one group. A creature that enters attacking was never declared. A separate
trigger for each matching attacker needs the per-creature event.

When exiling cards, specify **who can use them** independently of the library
or hand they came from. [Rocco, Street Chef](../src/card_definitions/mat/rocco_street_chef.rs)
pairs `PlayerSet::Each` on the libraries with `ExileRecipient::Owner` on the
permission. [Curse of Hospitality](../src/card_definitions/vow/curse_of_hospitality.rs)
takes a card from the damaged player's library and lets the damage dealer's
controller play it. Use `ExileRecipient::Player` with a single beneficiary.
Check whether the effect allows a land play, only a spell, or both.
Preserve the difference between spending mana of any color
and spending any type. `UntilNextEndStep` expires at the start of the
controller's next end step. `ThroughNextTurn` includes that player's entire
next turn. Use `LibraryExile::Remember` before a separate choice or test of
the actual results, and `LibraryExile::Link` when a later ability refers to
the same cards. Casting or playing a card during resolution requires a
separate offer.

## Reuse the count and keep the timing

[Atarka Beastbreaker](../src/card_definitions/pauper/atarka_beastbreaker.rs),
[Hologram Janeway](../src/card_definitions/trk/hologram_janeway.rs) and
[Cantankerous Captain](../src/card_definitions/trk/cantankerous_captain.rs)
all ask whether creatures you control have total power at least eight.
Use `StatValue::ControlledTotalCreaturePower` to sum signed powers, including
nonattackers. The three cards read that value at different times.

- Beastbreaker checks `ActivationGuard` when starting the activation. Losing a
  creature in response leaves the activation on the stack.
- Janeway checks when attackers are declared. A later pump spell cannot make a
  missed trigger appear.
- Captain gives the target +1/+0 first and then checks whether to grant menace.
  The bonus can bring the total to eight.

Use `CountFilter::controlled` for battlefield counts and
`CountFilter::in_your_graveyard` for cards in the controller's graveyard.
Use the borrowed world supplied to the evaluator for projected choices, including
mana payment. A live-board lookup can count a permanent that has already left in
the proposed payment.

## What to check before sharing a program

- **Targets and choices.** Bind targets in `TargetPlan` when the spell or
  ability goes on the stack. Use `ChooseObjects` for choices made during
  resolution. Target restrictions, rechecking legality and retargeting apply
  only to actual targets. Keep each independent target group, even when two
  groups can name the same permanent. Use `SelectGroup` to run an instruction
  on one of them. Use `all_targets` for one simultaneous move across groups,
  deduplicated by exact incarnation.
- **Source and controller.** A permanent may leave play, change controller or
  return as a new object. Use the event's exact object and the appropriate
  player. Preserve the controller of a countered spell for later instructions.
  For a new calculated amount, check `Instruction::visit_amounts` so source
  counters can still be read after departure.
- **One event or several.** Use `BattlefieldGroup` for the recipients of a
  simultaneous effect. Preserve “another”, token restrictions, and “one or
  more”. Keep triggers tied to individual entrants separate from batch triggers.
- **Costs.** `ActivationCost::ZERO` has no mana component. An explicit printed
  zero uses `ActivationCost::mana(ManaCost::ZERO)`. The distinction matters when
  deciding whether a player can use mana abilities during payment. Preserve
  the player who pays, the decline route and the instructions skipped when
  payment fails. A paid “if you do” and a “when you do” reflexive trigger can differ when a
  replacement prevents the event. The trigger requires the actual event.
- **Conditional instructions.** Count the instructions in each branch after
  you copy or shorten a program. Both
  [Diregraf Scavenger](../src/card_definitions/vow/diregraf_scavenger.rs)
  and [Soul-Shackled Zombie](../src/card_definitions/fdn/soul_shackled_zombie.rs)
  use `if_any_counted(1)` because `lose_and_gain_life(2)` is a single instruction.
  Check the branch where only a land is exiled. The Zombie can also exile
  two creatures from one graveyard and apply the life change just once.
- **Equipment.** Use `ActivatedAbility::equip` for a printed equip cost.
  A separate ability that attaches the Equipment, as on Horned Helm,
  Sparring Collar and Healer's Headdress, uses `Instruction::AttachSource`.
  This matters for mana from Freya Crescent and Bruenor Battlehammer's
  first equip each turn. Reconfigure is another distinct action.
- **Timing.** Use `When` to test a condition at trigger time. Use
  `InterveningIf` for conditions checked again at resolution. Put a check
  that applies only on resolution in `Instruction::If`. For instance,
  [Case of the Shattered Pact](../src/card_definitions/mkm/case_of_the_shattered_pact.rs)
  checks whether it is solved when combat starts. The ability still resolves if
  the Case leaves play. [Ghitu Journeymage](../src/card_definitions/dom/ghitu_journeymage.rs)
  checks for another Wizard at both points. Remove the only other Wizard
  [in response](../tests/dom_cards_black_red_interactions.rs) to test the second check.
  [Ashen Reaper](../src/card_definitions/mom/ashen_reaper.rs)
  triggers even if nothing has gone to the graveyard yet. Its condition can be
  satisfied by a spell in response. An optional
  modal trigger with no selected modes leaves the stack. Use
  `Instruction::optional_modes` with `SpellMode::no_modes` at index zero.
  A regular `Instruction::modal` treats a selected entry as a real mode.
- **Abilities and rules.** Group the fragments of a printed static ability
  together with its line and first layer. Check the effects of suppressing
  the source and the recipient separately. Independent printed abilities
  may stop applying at different times. Wind Zendikon animates a land and
  grants flying in one ability. Aerial Modification animates a Vehicle
  separately from its flying and stat bonus. Check both an ability loss on
  the Aura and one on its recipient.

## Client compatibility

This change moves `OBSERVATION_SCHEMA` from 271 to 272. Rust and Python read
the same [version file](../data/observation-schema.txt). A recorded sequence
of choices can change when two cards start sharing a decision. Check the
schema before reading stored observations. Regenerate traces using the
current legal actions and the matching engine and catalogue revision.

| Decision | Actions and visibility |
| --- | --- |
| Exiling from one's own hand | Read `effect_choice` and send `SelectResolutionExile` for each exact card. Only the chooser sees the candidates and picks. A revealed opponent's hand still uses `ChooseHandCard` for the first part of Specter's Shriek. |
| Discarding one matching card or two | Alpharael now uses `Discard` or `DeclineEffectPayment` like Thirst for Knowledge. The single-card choice has kind `DiscardOneMatchingOr`. The fallback uses mandatory discards. |
| Discarding a hand | Choose each card privately with `Discard`. Both players finish choosing before any cards move. This also applies when the effect remembers discarded cards or counts. |
| Optional hand replacement | Complete the public `ChooseOptional` decisions in active player order. For Raphael's Technique, only players who accepted then use private `Discard` actions. Shuffle effects skip that step. |
| Optional one-card discard followed by a draw, as on Fissure Wizard | The required payment is visible to the chooser as `required[player]`. The chooser uses `Discard` or `DeclineEffectPayment` in a private discard choice. |
| Paying life during resolution, as on Voracious Tome-Skimmer | The payer uses `PayResolutionLife` or `DeclineResolutionLife`. A player unable to pay skips the paid instructions. |
| Recovering one already public milled card, as on Seed of Hope | `RecoverMilled` carries the exact object or `None`. Both players see the public cards in `recovery_choice`. Multi-card selections still use `milled_choice`. |
| Choosing an Army | `ChooseArmy` uses the subtype in `AmassArmy`, including Goblin, Orc and Zombie. |
| An optional self-sacrifice such as Curse of Silence | Use `Sacrifice` with the exact object or `DeclineEffectPayment`. An optional sacrifice such as Insatiable Appetite identifies the choice as `Sacrifice`. |
| Aviary Mechanic and Ambrosia Whiteheart | Choose the permanent or decline in the same decision. |
| Choosing protection from a color, including Shelter | Use `ChooseKeyword` with a protection keyword for the chosen color. |
| A group of attackers, including Choco’s Birds | Read the first attacker from `event_object.object` and the rest from `semantic_objects`. A simple “you attack” trigger names no individual attacker. |
| A direct blocking restriction on an exact creature | Read `keyword_effects[].rules` and the effective keywords. `BlockerRestrictionView` retains required subtypes. |
| Spells offered during resolution | Check `resolution_free_casts.spell_kinds` for both paid and free offers. An absent or zero mask leaves the type unrestricted. The `paid` record describes payment and where the spell goes afterward. |
| Live continuous bonuses | Maja and Amulet of Safekeeping now derive bonuses from printed groups. Read effective stats without requiring a `live_static_sources` row. |
| Twitch and Rejoinder | Offer one `ChooseOptional` decision when the change is possible. Declining continues to the draw. |
| Payments of X life | Read the current clause indices for `ChooseCastCost`. The `Mana` clause remains due after paying life first, even for X = 0. Two `Life(1)` rows can represent separate payments. |
| Starfleet Academy | Use `ActivateMana` for either ability, including the activation with a mana cost. |
| A discard for ward | Use `Discard` or `DeclineResolutionMana` on Maha, Forum Necroscribe and Tragedy Feaster, as on Spectral Snatcher. The original targeting player pays for a copied ward. The same rule applies to Vein Ripper's creature sacrifice. |
| Ward requiring three sacrifices | Use `Sacrifice` or `DeclineEffectPayment` for both Valgavoth and Emrakul. |
| Simple ward or optional mana payments | Read `cost` and `life` on the request. Single payments such as Bloodfeather Phoenix no longer populate `costs` or `selected_cost`. A single cost without object choices needs no list of alternatives. Cetacean Ops requests one mana without a separate life payment. |
| Copied legendary status | The public copy recipe records `add_legendary` or `remove_legendary` for these exceptions. Use the effective legendary status when making the legend choice. |
| Top-of-library targets | `last_target_library_move.destination` represents the first position as `Top`. A choice between second from the top and bottom still uses `SecondFromTop` and `Bottom`. |
| Life gain restrictions | Check each player's `cannot_gain_life_until_cleanup`. The aggregate `life_gain_prohibited` is true when both players have that restriction, including from independent effects. |
| Creature forms | A single `animations` entry can include color along with creature types and base stats. |
| Blocking rules for all your creatures | Read `controlled_creatures_unblockable` for both Jace and Gatebreaker. Check legal blocks against the current board. |

### Updating Rust visitors

The Rust types also changed. A helper or associated constant can construct a
shared variant. Match the resulting variant and its fields when walking the
catalogue. These are useful starting points for older visitors.

| Earlier pattern | Match in the current definitions |
| --- | --- |
| `Draw` and `DrawScaled` | Read both the player set and the amount on `Instruction::Draw`. For mill, use `MillAmount::Amount` and preserve the special half-library and graveyard counts. |
| `Damage` and `DamageScaled` | Inspect `Damage` for the amount and damage mode. Check `DamageByObject` for a separate dealer and `DamagePlayers` for an untargeted player set. |
| `DamageBattlefield` and `DamageBattlefieldScaled` | Read the recipients on `AffectBattlefieldGroup` and the operation on `BattlefieldGroupEffect`. A group can take damage, change stats, gain keywords or receive counters. |
| `CreatureEntersYou` and `ArtifactEntersYou` | Read the relation, predicate and exclusion of the source on `TriggerCondition::Enters`. Keep `FilteredEntersBatchYou` separate. |
| `CreatureDies` and `CreatureDiesBatch` | Inspect `DepartureRule` on `BattlefieldDeparture` or `BattlefieldDepartureBatch`. Check the source restriction and actual destinations after replacements. |
| `MayPayMana` and `MayPayCostsFor` | Inspect `MayPayCosts` for the payer, cost alternatives and number of skipped instructions. A hybrid symbol on extort still has two ways to pay one price. |

`PutCounters` and `CreateTokens` also carry an `AmountValue` for fixed and
calculated values. Check `ObjectTarget` for zone, kinds and
relation, and `TargetRule::Spell` and `TargetRule::Ability` for stack restrictions.
`MilledFilter::Kinds` uses a 16-bit mask, including battles. For example,
use `CREATURE_KIND | ARTIFACT_KIND` for either type. Prefer an existing
rule such as `TargetRule::ARTIFACT_OR_CREATURE` for a plain target.
Use `colors::WHITE | colors::BLUE` for those color choices and
`ManaProduction::any_color(1)` for any one color. Colorless mana is a
separate choice.

Use an existing set or rules test as a table of examples when practical.
Exercise both cards through real decisions and include a case where their
printed differences matter. See the [focused workflow](../AGENTS.md),
[legality requirements](legality.md), and [fork audit](decision-forks.md).
